---
id: FN-ENG-1
title: Engineering functions, part 1 (BESSELI – IMABS)
app: grid
tiers_present: [V1, V2]
related_files: [kb/10_grid/14_functions/engineering-2.md, kb/10_grid/14_functions/math-trig-1.md]
sources_count: 30
function_count: 27
category_total: 54
---

# Engineering functions, part 1 of 2

**Official list:** "Engineering functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (54 entries, retrieved 2026-11-16). This part covers entries 1–27 and `engineering-2.md` covers entries 28–54. Field conventions are in the header of `math-trig-1.md`.

**Shared rules for base conversions** (BIN2*, DEC2*, HEX2*, OCT2*):
- Inputs in base 2, 8 or 16 are text of at most 10 digits. Negative values use 10-digit two's complement, with the top bit as the sign. This means 10 bits for binary, 30 for octal and 40 for hexadecimal.
- places pads the result with leading zeros. It is ignored for negative results, which always use 10 digits.
- Errors:
  - `#NUM!` for an invalid digit, a value out of range, or places too small, negative, or above 10 [UNVERIFIED upper bound].
  - `#VALUE!` for non-numeric places.
  - Non-integer places is truncated.
- DEC2* ranges:
  - DEC2BIN accepts −512 to 511.
  - DEC2OCT accepts −536,870,912 to 536,870,911.
  - DEC2HEX accepts −549,755,813,888 to 549,755,813,887.

**Shared rules for complex-number functions** (COMPLEX, IM*):
- Complex numbers are text of the form "x+yi" or "x+yj". The suffix must be lowercase i or j, and all arguments of one call must use the same suffix.
- Text that is not a valid complex number gives `#NUM!`. A logical value gives `#VALUE!`. Results are text.
- Real numbers are accepted as complex numbers with a zero imaginary part.

**Example verification:** examples were recomputed with LibreOffice. The IM*H, IMCOT, IMCSC, IMSEC and IMTAN results were computed by hand with standard complex arithmetic, because LibreOffice did not resolve those names.

### BESSELI
- **Category:** Engineering
- **Syntax:** BESSELI(x, n)
- **Arguments:** x — num, required; n — order ≥ 0, truncated, required.
- **Returns:** Number
- **Semantics:** Modified Bessel function of the first kind, Iₙ(x).
- **Errors:** `#VALUE!` for non-numeric input; `#NUM!` for n < 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** BESSELI
- **Example:** =BESSELI(1.5,1) → 0.981666429
- **Tier:** V2

### BESSELJ
- **Category:** Engineering
- **Syntax:** BESSELJ(x, n)
- **Arguments:** As for BESSELI.
- **Returns:** Number
- **Semantics:** Bessel function of the first kind, Jₙ(x).
- **Errors:** As for BESSELI.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** BESSELJ
- **Example:** =BESSELJ(1.5,1) → 0.557936508
- **Tier:** V2

### BESSELK
- **Category:** Engineering
- **Syntax:** BESSELK(x, n)
- **Arguments:** As for BESSELI; x > 0 [UNVERIFIED domain rule].
- **Returns:** Number
- **Semantics:** Modified Bessel function of the second kind, Kₙ(x).
- **Errors:** As for BESSELI.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** BESSELK
- **Example:** =BESSELK(1.5,1) → 0.277387804
- **Tier:** V2

### BESSELY
- **Category:** Engineering
- **Syntax:** BESSELY(x, n)
- **Arguments:** As for BESSELI; x > 0 [UNVERIFIED domain rule].
- **Returns:** Number
- **Semantics:** Bessel function of the second kind (Weber or Neumann), Yₙ(x).
- **Errors:** As for BESSELI.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** BESSELY
- **Example:** =BESSELY(1.5,1) → -0.412308627
- **Tier:** V2

### BIN2DEC
- **Category:** Engineering
- **Syntax:** BIN2DEC(number)
- **Arguments:** number — binary text of up to 10 bits, required.
- **Returns:** Number
- **Semantics:** Binary to decimal, with 10-bit two's complement for negative values.
- **Errors:** `#NUM!` for an invalid binary number or more than 10 digits.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** BIN2DEC
- **Example:** =BIN2DEC("101") → 5; =BIN2DEC("1111111111") → -1
- **Tier:** V1

### BIN2HEX
- **Category:** Engineering
- **Syntax:** BIN2HEX(number, [places])
- **Arguments:** number — binary text, required; places — optional.
- **Returns:** Text
- **Semantics:** Binary to hexadecimal.
- **Errors:** Base-conversion rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** BIN2HEX
- **Example:** =BIN2HEX("1101",4) → "000D"
- **Tier:** V2

### BIN2OCT
- **Category:** Engineering
- **Syntax:** BIN2OCT(number, [places])
- **Arguments:** As for BIN2HEX.
- **Returns:** Text
- **Semantics:** Binary to octal.
- **Errors:** Base-conversion rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** BIN2OCT
- **Example:** =BIN2OCT("1101") → "15"
- **Tier:** V2

### BITAND
- **Category:** Engineering
- **Syntax:** BITAND(number1, number2)
- **Arguments:** number1, number2 — integers from 0 to 2^48−1, required.
- **Returns:** Number
- **Semantics:** Bitwise AND.
- **Errors:** `#NUM!` for negative values, non-integers, or values above 2^48−1; `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** BITAND
- **Example:** =BITAND(12,10) → 8
- **Tier:** V2

### BITLSHIFT
- **Category:** Engineering
- **Syntax:** BITLSHIFT(number, shift_amount)
- **Arguments:** number — integer from 0 to 2^48−1; shift_amount — integer with |shift_amount| ≤ 53 (a negative value shifts right).
- **Returns:** Number
- **Semantics:** number × 2^shift_amount, keeping the integer part.
- **Errors:** `#NUM!` when out of range; `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** BITLSHIFT
- **Example:** =BITLSHIFT(5,3) → 40
- **Tier:** V2

### BITOR
- **Category:** Engineering
- **Syntax:** BITOR(number1, number2)
- **Arguments:** As for BITAND.
- **Returns:** Number
- **Semantics:** Bitwise OR.
- **Errors:** As for BITAND.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** BITOR
- **Example:** =BITOR(12,10) → 14
- **Tier:** V2

### BITRSHIFT
- **Category:** Engineering
- **Syntax:** BITRSHIFT(number, shift_amount)
- **Arguments:** As for BITLSHIFT (a negative value shifts left).
- **Returns:** Number
- **Semantics:** Integer part of number / 2^shift_amount.
- **Errors:** As for BITLSHIFT.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** BITRSHIFT
- **Example:** =BITRSHIFT(40,3) → 5
- **Tier:** V2

### BITXOR
- **Category:** Engineering
- **Syntax:** BITXOR(number1, number2)
- **Arguments:** As for BITAND.
- **Returns:** Number
- **Semantics:** Bitwise exclusive OR.
- **Errors:** As for BITAND.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** BITXOR
- **Example:** =BITXOR(12,10) → 6
- **Tier:** V2

### COMPLEX
- **Category:** Engineering
- **Syntax:** COMPLEX(real_num, i_num, [suffix])
- **Arguments:** real_num — required; i_num — required; suffix — "i" (default) or "j".
- **Returns:** Text
- **Semantics:** Builds "x+yi" text from the real and imaginary parts.
- **Errors:** `#VALUE!` for non-numeric parts or a suffix other than "i" or "j" (uppercase included).
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** COMPLEX
- **Example:** =COMPLEX(3,-4) → "3-4i"
- **Tier:** V2

### CONVERT
- **Category:** Engineering
- **Syntax:** CONVERT(number, from_unit, to_unit)
- **Arguments:** number — required; from_unit and to_unit — case-sensitive unit codes from the reference's table, required. Metric prefixes (for example "k", "m", "M") and binary prefixes ("ki", "Mi", …) can be attached where allowed.
- **Returns:** Number
- **Semantics:** Converts between units of the same quantity. The quantities are weight and mass, distance, time, pressure, force, energy, power, magnetism, temperature, volume, area, information and speed. The full code table must be reproduced from the reference page.
- **Errors:** `#N/A` for an unknown unit, or units of different quantities; `#VALUE!` for a non-numeric number.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** CONVERT
- **Example:** =CONVERT(10,"mi","km") → 16.09344; =CONVERT(100,"C","F") → 212
- **Tier:** V1

### DEC2BIN
- **Category:** Engineering
- **Syntax:** DEC2BIN(number, [places])
- **Arguments:** number — integer from −512 to 511, required; places — optional.
- **Returns:** Text
- **Semantics:** Decimal to binary, with 10-bit two's complement for negative values.
- **Errors:** Base-conversion rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DEC2BIN
- **Example:** =DEC2BIN(10,8) → "00001010"; =DEC2BIN(-1) → "1111111111"
- **Tier:** V1

### DEC2HEX
- **Category:** Engineering
- **Syntax:** DEC2HEX(number, [places])
- **Arguments:** number — integer within the 40-bit range, required; places — optional.
- **Returns:** Text
- **Semantics:** Decimal to hexadecimal.
- **Errors:** Base-conversion rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DEC2HEX
- **Example:** =DEC2HEX(255,4) → "00FF"
- **Tier:** V1

### DEC2OCT
- **Category:** Engineering
- **Syntax:** DEC2OCT(number, [places])
- **Arguments:** number — integer within the 30-bit range, required; places — optional.
- **Returns:** Text
- **Semantics:** Decimal to octal.
- **Errors:** Base-conversion rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DEC2OCT
- **Example:** =DEC2OCT(64) → "100"
- **Tier:** V2

### DELTA
- **Category:** Engineering
- **Syntax:** DELTA(number1, [number2])
- **Arguments:** number1 — required; number2 — optional, default 0.
- **Returns:** Number (1 or 0)
- **Semantics:** 1 when the two numbers are equal, otherwise 0 (Kronecker delta).
- **Errors:** `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** DELTA
- **Example:** =DELTA(5,5) → 1
- **Tier:** V2

### ERF
- **Category:** Engineering
- **Syntax:** ERF(lower_limit, [upper_limit])
- **Arguments:** lower_limit — required; upper_limit — optional (when omitted, the integral runs from 0 to lower_limit).
- **Returns:** Number
- **Semantics:** Error function integrated between the limits: erf(upper) − erf(lower).
- **Errors:** `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ERF
- **Example:** =ERF(0.5) → 0.520499878
- **Tier:** V2

### ERF.PRECISE
- **Category:** Engineering
- **Syntax:** ERF.PRECISE(x)
- **Arguments:** x — required.
- **Returns:** Number
- **Semantics:** erf(x) from 0 to x.
- **Errors:** `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: ERF)
- **Example:** =ERF.PRECISE(1) → 0.842700793
- **Tier:** V2

### ERFC
- **Category:** Engineering
- **Syntax:** ERFC(x)
- **Arguments:** x — required.
- **Returns:** Number
- **Semantics:** Complementary error function, 1 − erf(x).
- **Errors:** `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** ERFC
- **Example:** =ERFC(0.5) → 0.479500122
- **Tier:** V2

### ERFC.PRECISE
- **Category:** Engineering
- **Syntax:** ERFC.PRECISE(x)
- **Arguments:** x — required.
- **Returns:** Number
- **Semantics:** 1 − erf(x).
- **Errors:** `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2010
- **OpenFormula:** none (closest: ERFC)
- **Example:** =ERFC.PRECISE(1) → 0.157299207
- **Tier:** V2

### GESTEP
- **Category:** Engineering
- **Syntax:** GESTEP(number, [step])
- **Arguments:** number — required; step — optional, default 0.
- **Returns:** Number (1 or 0)
- **Semantics:** 1 when number ≥ step, otherwise 0.
- **Errors:** `#VALUE!` for non-numeric input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** GESTEP
- **Example:** =GESTEP(-1,0) → 0
- **Tier:** V2

### HEX2BIN
- **Category:** Engineering
- **Syntax:** HEX2BIN(number, [places])
- **Arguments:** number — hexadecimal text; for a negative value it must be ≥ FFFFFFFE00, for a positive one ≤ 1FF; places — optional.
- **Returns:** Text
- **Semantics:** Hexadecimal to binary.
- **Errors:** Base-conversion rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** HEX2BIN
- **Example:** =HEX2BIN("1F",8) → "00011111"
- **Tier:** V2

### HEX2DEC
- **Category:** Engineering
- **Syntax:** HEX2DEC(number)
- **Arguments:** number — hexadecimal text of up to 10 digits (40 bits), required.
- **Returns:** Number
- **Semantics:** Hexadecimal to decimal, with 40-bit two's complement for negative values.
- **Errors:** `#NUM!` for invalid hexadecimal.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** HEX2DEC
- **Example:** =HEX2DEC("1F") → 31; =HEX2DEC("FFFFFFFFFF") → -1
- **Tier:** V1

### HEX2OCT
- **Category:** Engineering
- **Syntax:** HEX2OCT(number, [places])
- **Arguments:** number — hexadecimal text within the octal range (negative ≥ FFE0000000, positive ≤ 1FFFFFFF); places — optional.
- **Returns:** Text
- **Semantics:** Hexadecimal to octal.
- **Errors:** Base-conversion rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** HEX2OCT
- **Example:** =HEX2OCT("1F") → "37"
- **Tier:** V2

### IMABS
- **Category:** Engineering
- **Syntax:** IMABS(inumber)
- **Arguments:** inumber — complex number, required.
- **Returns:** Number
- **Semantics:** Modulus √(x² + y²).
- **Errors:** Complex-number rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMABS
- **Example:** =IMABS("3+4i") → 5
- **Tier:** V2

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/besseli-function
- https://support.microsoft.com/en-us/excel/functions/besselj-function
- https://support.microsoft.com/en-us/excel/functions/besselk-function
- https://support.microsoft.com/en-us/excel/functions/bessely-function
- https://support.microsoft.com/en-us/excel/functions/bin2dec-function
- https://support.microsoft.com/en-us/excel/functions/bin2hex-function
- https://support.microsoft.com/en-us/excel/functions/bin2oct-function
- https://support.microsoft.com/en-us/excel/functions/bitand-function
- https://support.microsoft.com/en-us/excel/functions/bitlshift-function
- https://support.microsoft.com/en-us/excel/functions/bitor-function
- https://support.microsoft.com/en-us/excel/functions/bitrshift-function
- https://support.microsoft.com/en-us/excel/functions/bitxor-function
- https://support.microsoft.com/en-us/excel/functions/complex-function
- https://support.microsoft.com/en-us/excel/functions/convert-function
- https://support.microsoft.com/en-us/excel/functions/dec2bin-function
- https://support.microsoft.com/en-us/excel/functions/dec2hex-function
- https://support.microsoft.com/en-us/excel/functions/dec2oct-function
- https://support.microsoft.com/en-us/excel/functions/delta-function
- https://support.microsoft.com/en-us/excel/functions/erf-function
- https://support.microsoft.com/en-us/excel/functions/erf-precise-function
- https://support.microsoft.com/en-us/excel/functions/erfc-function
- https://support.microsoft.com/en-us/excel/functions/erfc-precise-function
- https://support.microsoft.com/en-us/excel/functions/gestep-function
- https://support.microsoft.com/en-us/excel/functions/hex2bin-function
- https://support.microsoft.com/en-us/excel/functions/hex2dec-function
- https://support.microsoft.com/en-us/excel/functions/hex2oct-function
- https://support.microsoft.com/en-us/excel/functions/imabs-function
