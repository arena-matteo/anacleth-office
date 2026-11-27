---
id: FN-DYNARR
title: Dynamic-array and LAMBDA functions (cross-reference)
app: grid
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/10_grid/13_formula-engine.md, kb/10_grid/14_functions/lookup-reference.md, kb/10_grid/14_functions/logical.md, kb/10_grid/14_functions/math-trig-1.md, kb/10_grid/14_functions/math-trig-2.md, kb/10_grid/14_functions/text.md]
sources_count: 7
function_count: 0
category_total: 0
---

# Dynamic-array and LAMBDA functions (cross-reference)

**Why this file has no function entries:** "Dynamic array and lambda" is not an official Microsoft category. The official list files these functions under Lookup and reference, Math and trigonometry, Logical, Text, Statistical and Information. Each function therefore keeps its single canonical entry in the official-category file (decision THINK §3C, approved as H4). That keeps the per-category counts equal to the official list. This file only indexes them and describes the behavior they share. `function_count` and `category_total` are therefore 0.

## 1. Shared array behavior

The rules below are specified once in the formula engine. Function entries refer to them in their **Array/spill** field.

| Topic | Rule (summary) | Canonical ID |
| --- | --- | --- |
| Spilling | An array result fills neighboring cells from the anchor cell. The spill range resizes automatically. Only the anchor can be edited. | GRD-FX-030 |
| Spill errors | Blocked, sheet edge, inside a table, merged cells, size that keeps changing, out of memory | GRD-FX-026 |
| Empty results | Functions that can return nothing (FILTER, UNIQUE, TAKE/DROP with 0) give `#CALC!` unless an `if_empty`-style argument is supplied | GRD-FX-027 |
| Spilled-range operator | `A2#` refers to the whole spill of the anchor A2 | GRD-FX-030 |
| Implicit intersection | `@` reduces an array or range to one value; legacy formulas show `@` where it applied | GRD-FX-029 |
| Lifting | Scalar functions applied to arrays work element by element | GRD-FX-031 |
| Legacy CSE arrays | Fixed-size `{=…}` blocks in old files | GRD-FX-032 |
| Array constants | `{1,2;3,4}` | GRD-FX-033 |
| Volatile sizes | RANDARRAY, and SEQUENCE sized by RAND, can give `#SPILL!` | GRD-FX-026, GRD-FX-035 |
| Storage | Dynamic formulas are stored as array formulas with dynamic-array cell metadata; FILTER and SORT carry the `_xlfn._xlws.` prefix | GRD-FX-030, GRD-FX-041 |

## 2. Shared LAMBDA behavior

| Topic | Rule (summary) | Canonical ID |
| --- | --- | --- |
| Binding | LET binds names to values for the rest of the formula; each value is evaluated once | GRD-FX-046 |
| Function values | LAMBDA creates a function that is called inline, `LAMBDA(x,x+1)(2)`, or named in the Name Manager and called by name; recursion is allowed for named LAMBDAs | GRD-FX-046, GRD-FX-014 |
| Helper calls | MAP, REDUCE, SCAN, BYROW, BYCOL and MAKEARRAY take a LAMBDA as their last argument. GROUPBY and PIVOTBY accept a function name in its place, for example SUM (an "eta-reduced" LAMBDA). | GRD-FX-046 |
| Errors | Wrong parameter count gives `#VALUE!`; an uncalled LAMBDA gives `#CALC!`; deep recursion gives `#NUM!` | GRD-FX-027, GRD-FX-046 |
| Optional parameters | ISOMITTED tests whether a parameter was passed | GRD-FX-046 |
| Storage | Functions use `_xlfn.`; parameters carry the `xlpm.` marker defined in the [MS-XLSX] grammar | GRD-FX-041, GRD-FX-046 |

**Planner note:** LAMBDA support needs function values to be first-class in the evaluator, closures over LET bindings, and a recursion limit. These requirements apply only if LAMBDA (V1) and the helper functions (V2) are built, and are listed so the engine design leaves room for them.

## 3. Index of array-returning and LAMBDA-family functions

"Canonical file" is where the full entry lives. The tier is copied from that entry, which is authoritative.

| Function | Official category | Canonical file | Returns array? | Tier |
| --- | --- | --- | --- | --- |
| FILTER | Lookup and reference | `lookup-reference.md` | Yes | MVP |
| SORT | Lookup and reference | `lookup-reference.md` | Yes | MVP |
| SORTBY | Lookup and reference | `lookup-reference.md` | Yes | MVP |
| UNIQUE | Lookup and reference | `lookup-reference.md` | Yes | MVP |
| XLOOKUP | Lookup and reference | `lookup-reference.md` | When the return area is 2-D | MVP |
| XMATCH | Lookup and reference | `lookup-reference.md` | When lookup_value is an array | V1 |
| TRANSPOSE | Lookup and reference | `lookup-reference.md` | Yes | MVP |
| CHOOSECOLS | Lookup and reference | `lookup-reference.md` | Yes | V1 |
| CHOOSEROWS | Lookup and reference | `lookup-reference.md` | Yes | V1 |
| DROP | Lookup and reference | `lookup-reference.md` | Yes | V1 |
| TAKE | Lookup and reference | `lookup-reference.md` | Yes | V1 |
| EXPAND | Lookup and reference | `lookup-reference.md` | Yes | V1 |
| HSTACK | Lookup and reference | `lookup-reference.md` | Yes | V1 |
| VSTACK | Lookup and reference | `lookup-reference.md` | Yes | V1 |
| TOCOL | Lookup and reference | `lookup-reference.md` | Yes | V1 |
| TOROW | Lookup and reference | `lookup-reference.md` | Yes | V1 |
| WRAPCOLS | Lookup and reference | `lookup-reference.md` | Yes | V1 |
| WRAPROWS | Lookup and reference | `lookup-reference.md` | Yes | V1 |
| GROUPBY | Lookup and reference | `lookup-reference.md` | Yes | V2 |
| PIVOTBY | Lookup and reference | `lookup-reference.md` | Yes | V2 |
| TRIMRANGE | Lookup and reference | `lookup-reference.md` | Yes | V2 |
| SEQUENCE | Math and trigonometry | `math-trig-2.md` | Yes | MVP |
| RANDARRAY | Math and trigonometry | `math-trig-2.md` | Yes | V1 |
| MMULT | Math and trigonometry | `math-trig-2.md` | Yes | V2 |
| MINVERSE | Math and trigonometry | `math-trig-2.md` | Yes | V2 |
| MUNIT | Math and trigonometry | `math-trig-2.md` | Yes | V2 |
| LET | Math and trigonometry; Logical | `math-trig-1.md`, `logical.md` | If its calculation does | V1 |
| LAMBDA | Logical | `logical.md` | If its calculation does | V1 |
| MAP | Logical | `logical.md` | Yes | V2 |
| REDUCE | Logical | `logical.md` | No (single accumulator) | V2 |
| SCAN | Logical | `logical.md` | Yes | V2 |
| BYROW | Logical | `logical.md` | Yes | V2 |
| BYCOL | Logical | `logical.md` | Yes | V2 |
| MAKEARRAY | Logical | `logical.md` | Yes | V2 |
| ISOMITTED | Information | `information.md` | No | V2 |
| TEXTSPLIT | Text | `text.md` | Yes | V1 |
| REGEXEXTRACT | Text | `text.md` | In return modes 1 and 2 | V2 |
| ARRAYTOTEXT | Text | `text.md` | No (one text value) | V2 |
| FREQUENCY | Statistical | `statistical-2.md` | Yes | V1 |
| LINEST | Statistical | `statistical-2.md` | Yes | V2 |
| LOGEST | Statistical | `statistical-2.md` | Yes | V2 |
| TREND | Statistical | `statistical-3.md` | Yes | V1 |
| GROWTH | Statistical | `statistical-2.md` | Yes | V2 |
| MODE.MULT | Statistical | `statistical-2.md` | Yes | V2 |

The tier consistency check is that an MVP function must not need V1-only engine features. FILTER, SORT, SORTBY, UNIQUE, SEQUENCE, XLOOKUP and TRANSPOSE (MVP) depend only on GRD-FX-030 and GRD-FX-031, which are MVP. LET and LAMBDA (V1) depend on GRD-FX-046 (V1).

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://support.microsoft.com/en-us/office/dynamic-array-formulas-and-spilled-array-behavior-205c6b06-03ba-4151-89a1-87a7eb36e531
- https://support.microsoft.com/en-us/office/implicit-intersection-operator-ce3be07b-0101-4450-a24e-c1c999be2b34
- https://support.microsoft.com/en-gb/excel/excel-functions-that-return-ranges-or-arrays
- https://support.microsoft.com/en-us/excel/functions/lambda-function
- https://support.microsoft.com/en-us/excel/functions/groupby-function
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/3d025add-118d-4413-9856-ab65712ec1b0
