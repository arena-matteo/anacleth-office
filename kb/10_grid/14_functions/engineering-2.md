---
id: FN-ENG-2
title: Engineering functions, part 2 (IMAGINARY – OCT2HEX)
app: grid
tiers_present: [V1, V2]
related_files: [kb/10_grid/14_functions/engineering-1.md]
sources_count: 30
function_count: 27
category_total: 54
---

# Engineering functions, part 2 of 2

**Official list:** "Engineering functions" section of https://support.microsoft.com/en-us/excel/excel-functions-by-category (54 entries, retrieved 2026-11-16). This part covers entries 28–54. The shared base-conversion and complex-number rules are in the header of `engineering-1.md`. Field conventions are in the header of `math-trig-1.md`.

**Complex results:** results are text with up to 15 significant digits per part [UNVERIFIED digit count]. Tiny rounding residues can appear: for example, IMPOWER("1+i",2) gives a real part of about 1.2E-16 instead of 0. The product must decide whether to reproduce or suppress such residues (see OQ list).

### IMAGINARY
- **Category:** Engineering
- **Syntax:** IMAGINARY(inumber)
- **Arguments:** inumber — complex number, required.
- **Returns:** Number
- **Semantics:** Imaginary coefficient y of x+yi.
- **Errors:** Complex-number rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMAGINARY
- **Example:** =IMAGINARY("3-4j") → -4
- **Tier:** V2

### IMARGUMENT
- **Category:** Engineering
- **Syntax:** IMARGUMENT(inumber)
- **Arguments:** inumber — required.
- **Returns:** Number (radians)
- **Semantics:** Argument θ = atan2(y, x).
- **Errors:** Complex-number rules; `#DIV/0!` for 0 [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMARGUMENT
- **Example:** =IMARGUMENT("1+i") → 0.785398163
- **Tier:** V2

### IMCONJUGATE
- **Category:** Engineering
- **Syntax:** IMCONJUGATE(inumber)
- **Arguments:** inumber — required.
- **Returns:** Text
- **Semantics:** Complex conjugate x − yi.
- **Errors:** Complex-number rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMCONJUGATE
- **Example:** =IMCONJUGATE("3+4i") → "3-4i"
- **Tier:** V2

### IMCOS
- **Category:** Engineering
- **Syntax:** IMCOS(inumber)
- **Arguments:** inumber — required.
- **Returns:** Text
- **Semantics:** Complex cosine.
- **Errors:** Complex-number rules (`#VALUE!` for logical input).
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMCOS
- **Example:** =IMCOS("1+i") → "0.833730025131149-0.988897705762865i"
- **Tier:** V2

### IMCOSH
- **Category:** Engineering
- **Syntax:** IMCOSH(inumber)
- **Arguments:** inumber — required.
- **Returns:** Text
- **Semantics:** Complex hyperbolic cosine.
- **Errors:** `#NUM!` for invalid complex text; `#VALUE!` for logical input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** IMCOSH
- **Example:** =IMCOSH("1+i") → ≈ "0.833730025+0.988897706i" (hand-computed, rounded)
- **Tier:** V2

### IMCOT
- **Category:** Engineering
- **Syntax:** IMCOT(inumber)
- **Arguments:** inumber — required.
- **Returns:** Text
- **Semantics:** Complex cotangent.
- **Errors:** As for IMCOSH.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** IMCOT
- **Example:** =IMCOT("1+i") → ≈ "0.217621562-0.868014143i" (hand-computed)
- **Tier:** V2

### IMCSC
- **Category:** Engineering
- **Syntax:** IMCSC(inumber)
- **Arguments:** inumber — required.
- **Returns:** Text
- **Semantics:** Complex cosecant, 1/sin(z).
- **Errors:** As for IMCOSH.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** IMCSC
- **Example:** =IMCSC("1+i") → ≈ "0.621518017-0.303931002i" (hand-computed)
- **Tier:** V2

### IMCSCH
- **Category:** Engineering
- **Syntax:** IMCSCH(inumber)
- **Arguments:** inumber — required.
- **Returns:** Text
- **Semantics:** Complex hyperbolic cosecant, 1/sinh(z).
- **Errors:** As for IMCOSH.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** IMCSCH
- **Example:** =IMCSCH("1+i") → ≈ "0.303931002-0.621518017i" (hand-computed)
- **Tier:** V2

### IMDIV
- **Category:** Engineering
- **Syntax:** IMDIV(inumber1, inumber2)
- **Arguments:** inumber1 — dividend, required; inumber2 — divisor, required.
- **Returns:** Text
- **Semantics:** Complex quotient.
- **Errors:** Complex-number rules; division by 0 gives `#NUM!` [UNVERIFIED].
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMDIV
- **Example:** =IMDIV("3+4i","1+2i") → "2.2-0.4i"
- **Tier:** V2

### IMEXP
- **Category:** Engineering
- **Syntax:** IMEXP(inumber)
- **Arguments:** inumber — required.
- **Returns:** Text
- **Semantics:** e^z = e^x(cos y + i sin y).
- **Errors:** Complex-number rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMEXP
- **Example:** =IMEXP("1+i") → "1.46869393991589+2.28735528717884i"
- **Tier:** V2

### IMLN
- **Category:** Engineering
- **Syntax:** IMLN(inumber)
- **Arguments:** inumber — non-zero, required.
- **Returns:** Text
- **Semantics:** Principal natural logarithm ln|z| + iθ.
- **Errors:** Complex-number rules; `#NUM!` for 0.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMLN
- **Example:** =IMLN("1+i") → "0.346573590279973+0.785398163397448i"
- **Tier:** V2

### IMLOG10
- **Category:** Engineering
- **Syntax:** IMLOG10(inumber)
- **Arguments:** inumber — non-zero, required.
- **Returns:** Text
- **Semantics:** Base-10 logarithm, ln(z)/ln 10.
- **Errors:** As for IMLN.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMLOG10
- **Example:** =IMLOG10("10i") → "1+0.682188176920921i"
- **Tier:** V2

### IMLOG2
- **Category:** Engineering
- **Syntax:** IMLOG2(inumber)
- **Arguments:** inumber — non-zero, required.
- **Returns:** Text
- **Semantics:** Base-2 logarithm, ln(z)/ln 2.
- **Errors:** As for IMLN.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMLOG2
- **Example:** =IMLOG2("8") → "3"
- **Tier:** V2

### IMPOWER
- **Category:** Engineering
- **Syntax:** IMPOWER(inumber, number)
- **Arguments:** inumber — required; number — real power (integer, fractional or negative), required.
- **Returns:** Text
- **Semantics:** zⁿ in polar form: rⁿ(cos nθ + i sin nθ).
- **Errors:** Complex-number rules; `#VALUE!` for a non-numeric power.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMPOWER
- **Example:** =IMPOWER("1+i",2) → "1.22464679914735E-16+2i" (LibreOffice result; mathematically 2i)
- **Tier:** V2

### IMPRODUCT
- **Category:** Engineering
- **Syntax:** IMPRODUCT(inumber1, [inumber2], …)
- **Arguments:** 1 to 255 complex numbers.
- **Returns:** Text
- **Semantics:** Complex product.
- **Errors:** Complex-number rules.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMPRODUCT
- **Example:** =IMPRODUCT("1+i","1-i") → "2"
- **Tier:** V2

### IMREAL
- **Category:** Engineering
- **Syntax:** IMREAL(inumber)
- **Arguments:** inumber — required.
- **Returns:** Number
- **Semantics:** Real coefficient x.
- **Errors:** Complex-number rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMREAL
- **Example:** =IMREAL("3+4i") → 3
- **Tier:** V2

### IMSEC
- **Category:** Engineering
- **Syntax:** IMSEC(inumber)
- **Arguments:** inumber — required.
- **Returns:** Text
- **Semantics:** Complex secant, 1/cos(z).
- **Errors:** `#NUM!` for invalid complex text; `#VALUE!` for logical input.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** IMSEC
- **Example:** =IMSEC("1+i") → ≈ "0.498337031+0.591083842i" (hand-computed)
- **Tier:** V2

### IMSECH
- **Category:** Engineering
- **Syntax:** IMSECH(inumber)
- **Arguments:** inumber — required.
- **Returns:** Text
- **Semantics:** Complex hyperbolic secant, 1/cosh(z).
- **Errors:** As for IMSEC.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** IMSECH
- **Example:** =IMSECH("1+i") → ≈ "0.498337031-0.591083842i" (hand-computed)
- **Tier:** V2

### IMSIN
- **Category:** Engineering
- **Syntax:** IMSIN(inumber)
- **Arguments:** inumber — required.
- **Returns:** Text
- **Semantics:** Complex sine.
- **Errors:** Complex-number rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMSIN
- **Example:** =IMSIN("1+i") → "1.29845758141598+0.634963914784736i"
- **Tier:** V2

### IMSINH
- **Category:** Engineering
- **Syntax:** IMSINH(inumber)
- **Arguments:** inumber — required.
- **Returns:** Text
- **Semantics:** Complex hyperbolic sine.
- **Errors:** As for IMSEC.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** IMSINH
- **Example:** =IMSINH("1+i") → ≈ "0.634963915+1.29845758i" (hand-computed)
- **Tier:** V2

### IMSQRT
- **Category:** Engineering
- **Syntax:** IMSQRT(inumber)
- **Arguments:** inumber — required.
- **Returns:** Text
- **Semantics:** Principal square root √r·(cos θ/2 + i sin θ/2).
- **Errors:** Complex-number rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMSQRT
- **Example:** =IMSQRT("-4") → "2i" (LibreOffice output; Excel may show a tiny real residue [UNVERIFIED])
- **Tier:** V2

### IMSUB
- **Category:** Engineering
- **Syntax:** IMSUB(inumber1, inumber2)
- **Arguments:** Both required.
- **Returns:** Text
- **Semantics:** Complex difference.
- **Errors:** Complex-number rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMSUB
- **Example:** =IMSUB("5+3i","2+i") → "3+2i"
- **Tier:** V2

### IMSUM
- **Category:** Engineering
- **Syntax:** IMSUM(inumber1, [inumber2], …)
- **Arguments:** 1 to 255 complex numbers.
- **Returns:** Text
- **Semantics:** Complex sum.
- **Errors:** Complex-number rules.
- **Array/spill:** Aggregates.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** IMSUM
- **Example:** =IMSUM("1+i","2-3i","4") → "7-2i"
- **Tier:** V2

### IMTAN
- **Category:** Engineering
- **Syntax:** IMTAN(inumber)
- **Arguments:** inumber — required.
- **Returns:** Text
- **Semantics:** Complex tangent.
- **Errors:** As for IMSEC.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2013
- **OpenFormula:** IMTAN
- **Example:** =IMTAN("1+i") → ≈ "0.271752585+1.08392333i" (hand-computed)
- **Tier:** V2

### OCT2BIN
- **Category:** Engineering
- **Syntax:** OCT2BIN(number, [places])
- **Arguments:** number — octal text; a negative value must be ≥ 7777777000 and a positive one ≤ 777; places — optional.
- **Returns:** Text
- **Semantics:** Octal to binary.
- **Errors:** Base-conversion rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** OCT2BIN
- **Example:** =OCT2BIN("17") → "1111"
- **Tier:** V2

### OCT2DEC
- **Category:** Engineering
- **Syntax:** OCT2DEC(number)
- **Arguments:** number — octal text of up to 10 digits (30 bits), required.
- **Returns:** Number
- **Semantics:** Octal to decimal, with two's complement for negative values.
- **Errors:** `#NUM!` for invalid octal.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** OCT2DEC
- **Example:** =OCT2DEC("17") → 15; =OCT2DEC("7777777777") → -1
- **Tier:** V2

### OCT2HEX
- **Category:** Engineering
- **Syntax:** OCT2HEX(number, [places])
- **Arguments:** number — octal text, required; places — optional.
- **Returns:** Text
- **Semantics:** Octal to hexadecimal.
- **Errors:** Base-conversion rules.
- **Array/spill:** Lifts.
- **Volatile:** N
- **Introduced:** Excel 2007 or earlier
- **OpenFormula:** OCT2HEX
- **Example:** =OCT2HEX("17",4) → "000F"
- **Tier:** V2

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/excel/functions/imaginary-function
- https://support.microsoft.com/en-us/excel/functions/imargument-function
- https://support.microsoft.com/en-us/excel/functions/imconjugate-function
- https://support.microsoft.com/en-us/excel/functions/imcos-function
- https://support.microsoft.com/en-us/excel/functions/imcosh-function
- https://support.microsoft.com/en-us/excel/functions/imcot-function
- https://support.microsoft.com/en-us/excel/functions/imcsc-function
- https://support.microsoft.com/en-us/excel/functions/imcsch-function
- https://support.microsoft.com/en-us/excel/functions/imdiv-function
- https://support.microsoft.com/en-us/excel/functions/imexp-function
- https://support.microsoft.com/en-us/excel/functions/imln-function
- https://support.microsoft.com/en-us/excel/functions/imlog10-function
- https://support.microsoft.com/en-us/excel/functions/imlog2-function
- https://support.microsoft.com/en-us/excel/functions/impower-function
- https://support.microsoft.com/en-us/excel/functions/improduct-function
- https://support.microsoft.com/en-us/excel/functions/imreal-function
- https://support.microsoft.com/en-us/excel/functions/imsec-function
- https://support.microsoft.com/en-us/excel/functions/imsech-function
- https://support.microsoft.com/en-us/excel/functions/imsin-function
- https://support.microsoft.com/en-us/excel/functions/imsinh-function
- https://support.microsoft.com/en-us/excel/functions/imsqrt-function
- https://support.microsoft.com/en-us/excel/functions/imsub-function
- https://support.microsoft.com/en-us/excel/functions/imsum-function
- https://support.microsoft.com/en-us/excel/functions/imtan-function
- https://support.microsoft.com/en-us/excel/functions/oct2bin-function
- https://support.microsoft.com/en-us/excel/functions/oct2dec-function
- https://support.microsoft.com/en-us/excel/functions/oct2hex-function
