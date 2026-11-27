---
id: FN-DATE
title: Date and time functions
app: grid
tiers_present: [MVP, V1]
related_files: [kb/10_grid/13_formula-engine.md, kb/10_grid/11_cell-model-data-entry.md, kb/10_grid/14_functions/financial-1.md]
sources_count: 28
function_count: 25
category_total: 25
---

# Date and time functions

**Official list:** "Date and time functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (25 entries, retrieved 2026-11-16). Field conventions are in the header of `math-trig-1.md`.

**Date model:**
- Dates are serial day numbers and times are fractions of a day (GRD-FX-039, GRD-FX-040).
- In the 1900 system, 2026-11-16 is serial 46342. The examples below assume the 1900 system.
- Results that are dates are serial numbers. The cell's number format makes them display as dates, and Grid applies a date format automatically when the cell was General (GRD-NUM entries).
- Arguments that are text are parsed with the active locale (XCT-LOC-001). Dates before 1900-01-01, or after 9999-12-31, are invalid.
- Day-count bases (used by YEARFRAC and by the financial functions): 0 = US (NASD) 30/360, 1 = actual/actual, 2 = actual/360, 3 = actual/365, 4 = European 30/360.

### DATE
- **Category:** Date and time
- **Syntax:** DATE(year, month, day)
- **Arguments:**
  - year — 0–9999. Values 0–1899 are added to 1900; 1900–9999 are used as given.
  - month — integer. Values above 12 roll into later years; values ≤ 0 roll back.
  - day — integer. Overflow rolls into later months; values ≤ 0 roll back.
- **Returns:** Number (date serial)
- **Semantics:** Builds a date serial from its parts, normalizing overflow. Includes the 1900 leap-year compatibility day (GRD-FX-039).
- **Errors:** `#NUM!` for year < 0 or ≥ 10000, or a result before the first valid date.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DATE
- **Example:** =DATE(2026,14,1) → 2027-02-01; =DATE(2026,11,16) → 46342
- **Tier:** MVP

### DATEDIF
- **Category:** Date and time
- **Syntax:** DATEDIF(start_date, end_date, unit)
- **Arguments:** start_date — required; end_date — required, ≥ start_date; unit — text, required: "Y" (whole years), "M" (whole months), "D" (days), "MD" (day difference ignoring months and years), "YM" (month difference ignoring years), "YD" (day difference ignoring years).
- **Returns:** Number
- **Semantics:** Difference between two dates in the chosen unit. Kept for compatibility with older spreadsheet programs. The reference warns that "MD" can give wrong results in some cases. DATEDIF is not offered by formula AutoComplete [UNVERIFIED].
- **Errors:** `#NUM!` when start_date > end_date; `#NUM!` or `#VALUE!` for an unknown unit [UNVERIFIED which].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DATEDIF
- **Example:** =DATEDIF(DATE(2020,3,15),DATE(2026,11,16),"Y") → 6; with "YM" → 8
- **Tier:** V1

### DATEVALUE
- **Category:** Date and time
- **Syntax:** DATEVALUE(date_text)
- **Arguments:** date_text — text in a date format that the locale recognizes, required.
- **Returns:** Number (date serial)
- **Semantics:** Converts date text to a serial number. Any time part is ignored. A missing year means the current year from the system clock.
- **Errors:** `#VALUE!` for unrecognized text or a date outside 1900-01-01 to 9999-12-31.
- **Array/spill:** Lifts.
- **Volatile:** N (although its result depends on the clock when the year is missing [UNVERIFIED volatility])
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DATEVALUE
- **Example:** =DATEVALUE("2026-11-16") → 46342
- **Tier:** MVP

### DAY
- **Category:** Date and time
- **Syntax:** DAY(serial_number)
- **Arguments:** serial_number — date, required.
- **Returns:** Number 1–31
- **Semantics:** Day of the month of the Gregorian date, whatever display calendar the cell uses (for example Hijri).
- **Errors:** `#VALUE!` for unparsable text; `#NUM!` for negative serials [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DAY
- **Example:** =DAY(DATE(2026,11,16)) → 16
- **Tier:** MVP

### DAYS
- **Category:** Date and time
- **Syntax:** DAYS(end_date, start_date)
- **Arguments:** end_date, start_date — dates or date text, required. Note that the end date comes first.
- **Returns:** Number
- **Semantics:** end_date − start_date in whole days. Text arguments are parsed with DATEVALUE, which drops any time part.
- **Errors:** `#NUM!` for numbers outside the valid date range; `#VALUE!` for unparsable text.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** DAYS
- **Example:** =DAYS(DATE(2026,12,25),DATE(2026,11,16)) → 39
- **Tier:** MVP

### DAYS360
- **Category:** Date and time
- **Syntax:** DAYS360(start_date, end_date, [method])
- **Arguments:** start_date, end_date — required; method — logical, optional: FALSE or omitted = US (NASD) rules, TRUE = European rules.
- **Returns:** Number (negative when start is after end)
- **Semantics:** Day count on a 360-day year (twelve 30-day months).
  - US rules: a start on the last day of a month becomes the 30th. An end on the 31st becomes the 1st of the next month when the start is before the 30th; otherwise it becomes the 30th.
  - European rules: any 31st becomes the 30th.
- **Errors:** `#VALUE!` for invalid dates.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DAYS360
- **Example:** =DAYS360(DATE(2026,1,31),DATE(2026,3,31)) → 60
- **Tier:** V1

### EDATE
- **Category:** Date and time
- **Syntax:** EDATE(start_date, months)
- **Arguments:** start_date — required; months — integer (truncated), required; negative values go back.
- **Returns:** Number (date serial)
- **Semantics:** Same day of the month, the given number of months away. When that day does not exist, the last day of the target month is used.
- **Errors:** `#VALUE!` for an invalid start_date.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** EDATE
- **Example:** =EDATE(DATE(2026,1,31),1) → 2026-02-28
- **Tier:** MVP

### EOMONTH
- **Category:** Date and time
- **Syntax:** EOMONTH(start_date, months)
- **Arguments:** start_date — required; months — integer (truncated), required.
- **Returns:** Number (date serial)
- **Semantics:** Last day of the month that lies the given number of months away.
- **Errors:** `#NUM!` for an invalid start_date or a result outside the valid range.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** EOMONTH
- **Example:** =EOMONTH(DATE(2026,11,16),1) → 2026-12-31
- **Tier:** MVP

### HOUR
- **Category:** Date and time
- **Syntax:** HOUR(serial_number)
- **Arguments:** serial_number — time as a number, text or result, required.
- **Returns:** Number 0–23
- **Semantics:** Hour of the fractional day.
- **Errors:** `#VALUE!` for unparsable text.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** HOUR
- **Example:** =HOUR(0.78125) → 18
- **Tier:** MVP

### ISOWEEKNUM
- **Category:** Date and time
- **Syntax:** ISOWEEKNUM(date)
- **Arguments:** date — required.
- **Returns:** Number 1–53
- **Semantics:** ISO 8601 week number: weeks start on Monday, and week 1 is the week that contains the year's first Thursday.
- **Errors:** `#NUM!` for an invalid number; `#VALUE!` for an invalid type.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** ISOWEEKNUM
- **Example:** =ISOWEEKNUM(DATE(2027,1,1)) → 53
- **Tier:** V1

### MINUTE
- **Category:** Date and time
- **Syntax:** MINUTE(serial_number)
- **Arguments:** serial_number — time, required.
- **Returns:** Number 0–59
- **Semantics:** Minute of the fractional day.
- **Errors:** `#VALUE!` for unparsable text.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MINUTE
- **Example:** =MINUTE("18:45:30") → 45
- **Tier:** MVP

### MONTH
- **Category:** Date and time
- **Syntax:** MONTH(serial_number)
- **Arguments:** serial_number — date, required.
- **Returns:** Number 1–12
- **Semantics:** Gregorian month of the date.
- **Errors:** `#VALUE!` for unparsable text.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** MONTH
- **Example:** =MONTH(DATE(2026,11,16)) → 11
- **Tier:** MVP

### NETWORKDAYS
- **Category:** Date and time
- **Syntax:** NETWORKDAYS(start_date, end_date, [holidays])
- **Arguments:** start_date, end_date — required; holidays — range or array of dates, optional.
- **Returns:** Number (negative when start is after end)
- **Semantics:** Whole working days between the two dates, both included. Saturdays, Sundays and the listed holidays are excluded.
- **Errors:** `#VALUE!` for any invalid date.
- **Array/spill:** start_date and end_date lift; holidays is consumed as a whole.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** NETWORKDAYS
- **Example:** =NETWORKDAYS(DATE(2026,11,16),DATE(2026,11,27),DATE(2026,11,26)) → 9
- **Tier:** MVP

### NETWORKDAYS.INTL
- **Category:** Date and time
- **Syntax:** NETWORKDAYS.INTL(start_date, end_date, [weekend], [holidays])
- **Arguments:**
  - weekend — optional. A code: 1 or omitted = Saturday/Sunday; 2 = Sunday/Monday; 3 = Monday/Tuesday; 4 = Tuesday/Wednesday; 5 = Wednesday/Thursday; 6 = Thursday/Friday; 7 = Friday/Saturday; 11–17 = a single day from Sunday to Saturday. Or a 7-character mask of 0/1, Monday first, where 1 marks a non-working day.
  - The other arguments are as for NETWORKDAYS.
- **Returns:** Number
- **Semantics:** Like NETWORKDAYS, but with a configurable weekend.
- **Errors:** `#VALUE!` for an invalid weekend string or invalid dates; `#NUM!` for an invalid weekend number.
- **Array/spill:** As for NETWORKDAYS.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none
- **Example:** =NETWORKDAYS.INTL(DATE(2026,11,16),DATE(2026,11,27),"0000011") → 10
- **Tier:** V1

### NOW
- **Category:** Date and time
- **Syntax:** NOW()
- **Arguments:** none
- **Returns:** Number (date and time serial)
- **Semantics:** Current date and time from the system clock, refreshed only when the sheet recalculates. It is not a live clock.
- **Errors:** none
- **Array/spill:** No arguments.
- **Volatile:** Y
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** NOW
- **Example:** =NOW() on 2026-11-16 at 12:00 → 46342.5
- **Tier:** MVP

### SECOND
- **Category:** Date and time
- **Syntax:** SECOND(serial_number)
- **Arguments:** serial_number — time, required.
- **Returns:** Number 0–59
- **Semantics:** Second of the fractional day.
- **Errors:** `#VALUE!` for unparsable text.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** SECOND
- **Example:** =SECOND("18:45:30") → 30
- **Tier:** MVP

### TIME
- **Category:** Date and time
- **Syntax:** TIME(hour, minute, second)
- **Arguments:** hour, minute, second — each 0–32767, required. Overflow carries into the next unit, and hours wrap modulo 24.
- **Returns:** Number in [0, 1)
- **Semantics:** Fraction of a day for the given time.
- **Errors:** `#NUM!` for a negative total [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TIME
- **Example:** =TIME(27,30,0) → 0.145833… (3:30); =TIME(12,0,0) → 0.5
- **Tier:** MVP

### TIMEVALUE
- **Category:** Date and time
- **Syntax:** TIMEVALUE(time_text)
- **Arguments:** time_text — time text that the locale recognizes, required.
- **Returns:** Number in [0, 1)
- **Semantics:** Converts time text to a fraction of a day. Any date part is ignored.
- **Errors:** `#VALUE!` for unrecognized text.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TIMEVALUE
- **Example:** =TIMEVALUE("6:00 PM") → 0.75
- **Tier:** MVP

### TODAY
- **Category:** Date and time
- **Syntax:** TODAY()
- **Arguments:** none
- **Returns:** Number (date serial, integer)
- **Semantics:** Current date from the system clock, refreshed on recalculation.
- **Errors:** none
- **Array/spill:** No arguments.
- **Volatile:** Y
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** TODAY
- **Example:** =TODAY() on 2026-11-16 → 46342
- **Tier:** MVP

### WEEKDAY
- **Category:** Date and time
- **Syntax:** WEEKDAY(serial_number, [return_type])
- **Arguments:** serial_number — date, required; return_type — optional:
  - 1 or omitted: Sunday = 1 … Saturday = 7.
  - 2: Monday = 1 … Sunday = 7. 3: Monday = 0 … Sunday = 6.
  - 11–17: numbering starts at 1 on Monday (11), Tuesday (12), and so on up to Sunday (17).
- **Returns:** Number
- **Semantics:** Day of the week. Values for dates before 1900-03-01 are wrong in the 1900 system, which is reproduced for compatibility (GRD-FX-039).
- **Errors:** `#NUM!` for an invalid return_type or an out-of-range serial.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** WEEKDAY
- **Example:** =WEEKDAY(DATE(2026,11,16)) → 2 (Monday); with return_type 2 → 1
- **Tier:** MVP

### WEEKNUM
- **Category:** Date and time
- **Syntax:** WEEKNUM(serial_number, [return_type])
- **Arguments:** serial_number — date, required; return_type — optional: 1 or omitted = weeks start Sunday; 2 or 11 = Monday; 12–17 = Tuesday … Sunday (all "system 1": the week containing January 1 is week 1); 21 = Monday-start ISO-style ("system 2").
- **Returns:** Number
- **Semantics:** Week number within the year under the chosen system.
- **Errors:** `#NUM!` for an out-of-range serial or an invalid return_type.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** WEEKNUM
- **Example:** =WEEKNUM(DATE(2026,11,16)) → 47
- **Tier:** V1

### WORKDAY
- **Category:** Date and time
- **Syntax:** WORKDAY(start_date, days, [holidays])
- **Arguments:** start_date — required; days — integer, negative goes back, required; holidays — optional.
- **Returns:** Number (date serial)
- **Semantics:** The date that lies `days` working days away. Saturdays, Sundays and holidays are skipped.
- **Errors:** `#VALUE!` for invalid dates; `#NUM!` for an invalid result date.
- **Array/spill:** start_date and days lift.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** WORKDAY
- **Example:** =WORKDAY(DATE(2026,11,20),1) → 2026-11-23 (Friday → Monday)
- **Tier:** MVP

### WORKDAY.INTL
- **Category:** Date and time
- **Syntax:** WORKDAY.INTL(start_date, days, [weekend], [holidays])
- **Arguments:** start_date and days are truncated to integers; weekend uses the codes or 0/1 mask of NETWORKDAYS.INTL; holidays — optional.
- **Returns:** Number (date serial)
- **Semantics:** WORKDAY with a configurable weekend. days = 0 returns start_date.
- **Errors:** `#VALUE!` for an invalid weekend string or invalid dates; `#NUM!` for an invalid weekend number or result.
- **Array/spill:** start_date and days lift.
- **Volatile:** N
- **Introduced:** Excel 2010 (listed in [MS-XLSX] §2.2.3 as `WORKDAY.INTL`, without the `_xlfn.` prefix)
- **OpenFormula:** none
- **Example:** =WORKDAY.INTL(DATE(2026,11,19),1,7) → 2026-11-22 (Friday and Saturday are the weekend)
- **Tier:** V1

### YEAR
- **Category:** Date and time
- **Syntax:** YEAR(serial_number)
- **Arguments:** serial_number — date, required.
- **Returns:** Number 1900–9999
- **Semantics:** Gregorian year of the date.
- **Errors:** `#VALUE!` for unparsable text.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** YEAR
- **Example:** =YEAR(DATE(2026,11,16)) → 2026
- **Tier:** MVP

### YEARFRAC
- **Category:** Date and time
- **Syntax:** YEARFRAC(start_date, end_date, [basis])
- **Arguments:** start_date, end_date — truncated to integers, required; basis — 0–4, optional, default 0 (see the header).
- **Returns:** Number
- **Semantics:** Fraction of a year between the two dates under the chosen day-count basis. The reference notes that basis 0 can be wrong when start_date is the last day of February.
- **Errors:** `#VALUE!` for invalid dates; `#NUM!` for a basis outside 0–4.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** YEARFRAC
- **Example:** =YEARFRAC(DATE(2026,1,1),DATE(2026,7,1),3) → 0.495890411
- **Tier:** V1

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/date-function
- https://support.microsoft.com/en-us/excel/functions/datedif-function
- https://support.microsoft.com/en-us/excel/functions/datevalue-function
- https://support.microsoft.com/en-us/excel/functions/day-function
- https://support.microsoft.com/en-us/excel/functions/days-function
- https://support.microsoft.com/en-us/excel/functions/days360-function
- https://support.microsoft.com/en-us/excel/functions/edate-function
- https://support.microsoft.com/en-us/excel/functions/eomonth-function
- https://support.microsoft.com/en-us/excel/functions/hour-function
- https://support.microsoft.com/en-us/excel/functions/isoweeknum-function
- https://support.microsoft.com/en-us/excel/functions/minute-function
- https://support.microsoft.com/en-us/excel/functions/month-function
- https://support.microsoft.com/en-us/excel/functions/networkdays-function
- https://support.microsoft.com/en-us/excel/functions/networkdays-intl-function
- https://support.microsoft.com/en-us/excel/functions/now-function
- https://support.microsoft.com/en-us/excel/functions/second-function
- https://support.microsoft.com/en-us/excel/functions/time-function
- https://support.microsoft.com/en-us/excel/functions/timevalue-function
- https://support.microsoft.com/en-us/excel/functions/today-function
- https://support.microsoft.com/en-us/excel/functions/weekday-function
- https://support.microsoft.com/en-us/excel/functions/weeknum-function
- https://support.microsoft.com/en-us/excel/functions/workday-function
- https://support.microsoft.com/en-us/excel/functions/workday-intl-function
- https://support.microsoft.com/en-us/excel/functions/year-function
- https://support.microsoft.com/en-us/excel/functions/yearfrac-function
