---
id: SCOPE
title: Scope, out-of-scope list, tier definitions, ID scheme and glossary
app: all
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/00_INDEX.md, kb/02_launcher-and-shell.md, kb/40_cross-cutting.md, kb/90_handoff/feature-matrix.md, kb/90_handoff/open-questions.md]
sources_count: 12
---

# Scope, out-of-scope list, tier definitions, ID scheme and glossary

This file is the contract the rest of the knowledge base (KB) builds on. Every other file uses the tier definitions, ID scheme, area codes and entry formats defined here.

## 1. Product scope

| Aspect | Decision recorded in the KB |
| --- | --- |
| Product | **Anacleth Office** (short: Anacleth), one portable desktop application. A launcher opens one of three editors: **Anacleth Table** (spreadsheet, KB working name **Grid**, IDs `GRD-`), **Anacleth Scribe** (word processor, KB working name **Page**, IDs `PAG-`) and **Anacleth Slide** (presentation editor, KB working name **Deck**, IDs `DCK-`). Names decided by the product owner on 2026-11-16; the KB keeps the working names and ID prefixes. |
| Visual identity | Watercolor theme on a paper/cardstock look: light blue for Scribe, light green for Table, light orange for Slide (OQ-018). |
| Reference behavior | Microsoft Excel, Word and PowerPoint as shipped with Microsoft 365 ("Excel 365 baseline"). Older versions are mentioned only where file compatibility depends on them. |
| Platforms | Windows, macOS, Linux. |
| Portability | No installer and no admin rights. Settings, caches, recovery data and templates live next to the executable or in a folder the user picks. See SHL-PRT-001. |
| Connectivity | Offline by default. The core never opens a network connection: no telemetry, accounts or update checks. Features that need the internet (online pictures/icons, live captions, co-authoring, e-mail sending, map data, dictionary download) are optional modules, off by default, used only on explicit user action (OQ-017, decided 2026-11-16). |
| Native formats | OOXML (`.xlsx`, `.docx`, `.pptx`, ECMA-376 / ISO/IEC 29500) is primary. ODF (`.ods`, `.odt`, `.odp`) is secondary. |
| Priority | Grid is the primary focus, and its formula and function coverage is the most exhaustive part of the KB. |
| Nature of "light" | A curated subset ranked by tier, not feature parity. |
| Tech stack | Decided after the KB was written: see OQ-001 and OQ-004 in `kb/90_handoff/open-questions.md`. Feature entries stay technology-neutral. |
| KB language | English. Product UI: Italian and English (OQ-008). |

## 2. Out of scope (tier OUT for the whole product)

Items listed here never appear as MVP, V1 or V2 anywhere in the KB. If a feature file mentions one, it is only to say how the item is handled when found in an imported file. Usually it is preserved as opaque data or dropped, and the file-io files define which.

| Item | Reason |
| --- | --- |
| VBA, macros, macro recording, macro-enabled formats (`.xlsm`, `.docm`, `.pptm` macro parts) | Executable content; large attack surface; needs a language runtime. Macro parts in imported files are never executed. |
| Power Query, Power Pivot, data model, OLAP connections | Server/data-model engines; not light. |
| Cube functions (whole Cube category, listed in §2.1) | Need an OLAP server connection, which the offline constraint forbids. |
| Web/network functions (Web category in §2.1, plus STOCKHISTORY, and IMAGE when the source is a URL) | Network access is forbidden. |
| Add-in and automation functions (§2.1) | Need external code libraries or add-ins. |
| Cloud data types (Stocks, Geography and similar linked types) | Need an online service. |
| Co-authoring, sharing, comments synced to a service, presence | Need a server. |
| Copilot and any generative or AI feature, including "Ideas"/"Analyze Data" style insights and designer suggestions | Excluded by product constraint. |
| Add-ins (COM, Office Web Add-ins, XLL) | Executable third-party code. |
| Embedded OLE object editing | Needs the host application of the embedded object. The object's preview image may still be displayed. |
| Online pictures, stock images, icons library, 3D models from online catalogs | Network access. |
| Translation, dictation, read-aloud services that rely on online engines | Network access. Offline equivalents would be V2 at most and are not specified. |
| Digital signatures with online certificate validation, Information Rights Management | Need online services. |
| Account-bound features (OneDrive/SharePoint save locations, version history in the cloud) | Need an account and network. |

#### 2.1 Excluded function categories (official list, 2026-11-16)

These official Microsoft function categories have no file under `kb/10_grid/14_functions/`. Each function is listed here once, with tier OUT.

| Function | Official category | Tier | Reason |
| --- | --- | --- | --- |
| CUBEKPIMEMBER | Cube | OUT | Needs an OLAP cube connection |
| CUBEMEMBER | Cube | OUT | Needs an OLAP cube connection |
| CUBEMEMBERPROPERTY | Cube | OUT | Needs an OLAP cube connection |
| CUBERANKEDMEMBER | Cube | OUT | Needs an OLAP cube connection |
| CUBESET | Cube | OUT | Needs an OLAP cube connection |
| CUBESETCOUNT | Cube | OUT | Needs an OLAP cube connection |
| CUBEVALUE | Cube | OUT | Needs an OLAP cube connection |
| ENCODEURL | Web | OUT | Web category excluded as a whole (THINK §3D). The function itself is pure text processing; reconsidering it is listed in OQ "Web-category ENCODEURL". |
| FILTERXML | Web | OUT | Named OUT by the product brief |
| WEBSERVICE | Web | OUT | Network call |
| CALL | User-defined (add-ins) | OUT | Calls native code in a DLL |
| EUROCONVERT | User-defined (add-ins) | OUT | Provided by an add-in, not the core engine |
| REGISTER.ID | User-defined (add-ins) | OUT | Registers native code |

The official list counts 7 Cube, 3 Web and 3 add-in functions, and the table above has all 13.

**Handling in files:** a formula that calls one of these functions must keep its formula text when a file is loaded and saved. It evaluates to an error value. Which error to show (`#NAME?` or a dedicated "unsupported" state) is an open question (OQ list). Cached results stored in the file stay visible until the next recalculation, per GRD-FX entries.

## 3. Tier definitions

| Tier | Meaning | Test the Planner can apply |
| --- | --- | --- |
| **MVP** | Needed for a credible lightweight first release. A typical office user can create, open, edit, print and save everyday files without hitting a wall. | Removing it would make a common, everyday file unusable or visibly broken. |
| **V1** | First increment after MVP: widely used features whose absence is noticeable but has a workaround. | Used routinely by a large share of users, but not on most files. |
| **V2** | Advanced, specialist or rarely used features, kept for completeness. | Used by power users or specific professions. |
| **OUT** | Will not be built. Each OUT item states a reason. | Conflicts with a hard constraint (offline, no code execution, no AI), or costs far more than its value in a light product. |

**Consistency rule:** no item may depend on an item with a later tier. MVP items depend only on MVP items, V1 on MVP or V1, and V2 on MVP, V1 or V2. OUT items may depend on anything. `kb/90_handoff/feature-matrix.md` makes this checkable.

#### 3.1 Where the MVP line falls (rationale)

The MVP line is set by **round-trip credibility of everyday files** and not by feature counts. A user must be able to open a typical `.xlsx`, `.docx` or `.pptx` received by email, see it rendered correctly, edit text, numbers and formulas, apply common formatting, and print or save it as PDF and back to the same format without losing content they did not touch.

For Grid this pulls into MVP the core of the formula engine, including dynamic arrays. Modern files contain spilled formulas, and showing them as errors would visibly break the file. It also pulls in the functions used in ordinary business sheets: arithmetic aggregation, rounding, logical tests, text cleanup, dates, and the main lookup family. Number formats, basic conditional formatting, sort and filter, freeze panes and common charts are MVP too.

Deep statistical distributions, engineering conversions, most financial securities functions, pivot tables, advanced chart types, animation editing, spelling, and accessibility checkers go to V1 or V2. By the same rule, Page shows tracked changes and lets the user accept or reject them at MVP, because received documents often contain revisions. The scope of tracked-changes support at MVP is open (OQ-015), and so is whether the MVP slide show plays animations from received decks (OQ-016). They are valuable, but a file that contains them must still **open, keep its formula text or data, and show the stored results**. Losing that content would breach the round-trip rule, which is why preservation of unsupported content is itself MVP in the file-io files.

## 4. ID scheme

- Feature ID format: `<APP>-<AREA>-<NNN>`. NNN is a three-digit sequence number, unique within its APP-AREA and never reused, even if a feature is removed.
- Functions are identified by their official name (for example `XLOOKUP`) and carry no feature ID.
- Cross-references always use IDs or function names, never page numbers or line numbers.

| APP | Scope | File(s) |
| --- | --- | --- |
| SHL | Launcher and application shell | `kb/02_launcher-and-shell.md` |
| XCT | Cross-cutting services shared by all editors | `kb/40_cross-cutting.md` |
| GRD | Grid (spreadsheet) | `kb/10_grid/*` |
| PAG | Page (word processor) | `kb/20_page/*` |
| DCK | Deck (presentation editor) | `kb/30_deck/*` |

#### 4.1 Area code registry

| ID prefix | Area | File |
| --- | --- | --- |
| SHL-LCH | Launcher | `kb/02_launcher-and-shell.md` |
| SHL-REC | Recent files | `kb/02_launcher-and-shell.md` |
| SHL-SET | Settings | `kb/02_launcher-and-shell.md` |
| SHL-PRT | Portable storage layout | `kb/02_launcher-and-shell.md` |
| SHL-WIN | Window and document management | `kb/02_launcher-and-shell.md` |
| XCT-UND | Undo/redo | `kb/40_cross-cutting.md` |
| XCT-CLP | Clipboard | `kb/40_cross-cutting.md` |
| XCT-PRN | Print | `kb/40_cross-cutting.md` |
| XCT-PDF | PDF export | `kb/40_cross-cutting.md` |
| XCT-ASV | Autosave and crash recovery | `kb/40_cross-cutting.md` |
| XCT-LOC | Internationalization and locale | `kb/40_cross-cutting.md` |
| XCT-ACC | Accessibility | `kb/40_cross-cutting.md` |
| XCT-FNT | Fonts | `kb/40_cross-cutting.md` |
| XCT-SPL | Spelling and proofing | `kb/40_cross-cutting.md` |
| XCT-FND | Shared find/replace infrastructure | `kb/40_cross-cutting.md` |
| XCT-LOG | Diagnostic logging | `kb/40_cross-cutting.md` |
| GRD-UI | User-interface layout | `kb/10_grid/10_ui-layout.md` |
| GRD-CEL | Cell model and data entry | `kb/10_grid/11_cell-model-data-entry.md` |
| GRD-NUM | Number formats | `kb/10_grid/11_cell-model-data-entry.md` |
| GRD-SHT | Sheets and workbook structure | `kb/10_grid/11_cell-model-data-entry.md` |
| GRD-FMT | Formatting, styles, conditional formatting | `kb/10_grid/12_formatting.md` |
| GRD-FX | Formula engine | `kb/10_grid/13_formula-engine*.md` |
| GRD-DAT | Data tools | `kb/10_grid/15_data-tools.md` |
| GRD-TBL | Tables (structured ranges) | `kb/10_grid/15_data-tools.md` |
| GRD-PVT | Pivot tables | `kb/10_grid/15_data-tools.md` |
| GRD-CHT | Charts and sparklines | `kb/10_grid/16_charts.md` |
| GRD-KEY | Keyboard shortcuts | `kb/10_grid/17_shortcuts.md` |
| GRD-IO | File input/output | `kb/10_grid/18_file-io.md` |
| GRD-PGS | Page setup and print layout (Grid) | `kb/10_grid/18_file-io.md` |
| PAG-UI | User-interface layout | `kb/20_page/200_ui-layout.md` |
| PAG-TXT | Character formatting | `kb/20_page/201_text-and-paragraph.md` |
| PAG-PAR | Paragraph formatting | `kb/20_page/201_text-and-paragraph.md` |
| PAG-STY | Styles | `kb/20_page/202_styles.md` |
| PAG-LAY | Page layout and sections | `kb/20_page/203_page-layout-sections.md` |
| PAG-TBL | Tables | `kb/20_page/204_tables.md` |
| PAG-IMG | Images and shapes | `kb/20_page/205_images-shapes.md` |
| PAG-LST | Lists | `kb/20_page/206_lists.md` |
| PAG-REF | References (TOC, footnotes, captions, fields) | `kb/20_page/207_references.md` |
| PAG-REV | Review (comments, track changes) | `kb/20_page/208_review.md` |
| PAG-KEY | Keyboard shortcuts | `kb/20_page/209_shortcuts.md` |
| PAG-IO | File input/output | `kb/20_page/210_file-io.md` |
| DCK-UI | User-interface layout | `kb/30_deck/300_ui-layout.md` |
| DCK-SLD | Slides and layouts | `kb/30_deck/301_slides-and-layouts.md` |
| DCK-MST | Masters and themes | `kb/30_deck/302_masters-themes.md` |
| DCK-OBJ | Text, shapes, images | `kb/30_deck/303_text-shapes-images.md` |
| DCK-TBC | Tables and charts | `kb/30_deck/304_tables-charts.md` |
| DCK-ANI | Transitions and animations | `kb/30_deck/305_transitions-animations.md` |
| DCK-SHW | Slide show and presenter view | `kb/30_deck/306_slideshow-presenter-view.md` |
| DCK-KEY | Keyboard shortcuts | `kb/30_deck/307_shortcuts.md` |
| DCK-IO | File input/output | `kb/30_deck/308_file-io.md` |

## 5. Entry formats

#### 5.1 Feature entry (every file except `14_functions/*`)

```text
  ### <APP>-<AREA>-<NNN> — <Name>
  - **User task:** what the user is trying to achieve
  - **Behavior:** precise, testable description of what happens
  - **UI location:** Tab › Group › Control; context menu; shortcut (or "none")
  - **Inputs/outputs:** data the feature consumes and produces
  - **Edge cases:** boundary conditions and their required handling
  - **OOXML mapping:** part and element, for example xl/styles.xml › cellXfs › xf (or "none (application state)")
  - **Tier:** MVP | V1 | V2 | OUT (reason)
  - **Depends on:** comma-separated IDs, or none
```

#### 5.2 Function entry (`kb/10_grid/14_functions/*`)

```text
  ### FUNCTIONNAME
  - **Category:** official category
  - **Syntax:** FUNCTIONNAME(arg1, [arg2], ...)
  - **Arguments:** each argument with type, required/optional and default
  - **Returns:** result type
  - **Semantics:** what the function computes, in the KB's own words
  - **Errors:** error values raised and the conditions that cause them
  - **Array/spill:** how array arguments are treated and whether the result spills
  - **Volatile:** Y or N
  - **Introduced:** first Excel version per the official list's marker ("Excel 2007 or earlier" when the list has no marker)
  - **OpenFormula:** same name in OpenFormula (ODF 1.3 Part 4), the equivalent name, or "none"
  - **Example:** formula → expected result
  - **Tier:** MVP | V1 | V2 | OUT (reason)
```

Function-file front matter adds `function_count` (entries in this file) and `category_total` (official count for the category, with the list URL cited in the file header). A row of the official list that names two functions (for example "FIND, FINDB") is kept as one entry, so counts match the official list row by row.

#### 5.3 Markers used in all files
- `[UNVERIFIED]` marks a claim that could not be confirmed in an authoritative source on the retrieval date.
- `[MVP]` marks UI elements in wireframes that belong to the MVP.
- **Planner note:** marks a stack-relevant implication. It records a consequence and never makes a choice.
- `see OQ-NNN` points to `kb/90_handoff/open-questions.md`.

## 6. Glossary

| Term | Meaning in this KB |
| --- | --- |
| Workbook | A Grid document: an ordered set of sheets saved as one file. |
| Sheet / worksheet | A two-dimensional grid of cells inside a workbook. Excel 365 sizes are 1,048,576 rows × 16,384 columns (see GRD-CEL entries for the cited limit). |
| Cell | The intersection of a row and a column. It holds a value or a formula plus formatting. |
| Range | A rectangular block of cells, written as two corner references joined by a colon (A1:C3). |
| Reference style | A1 (column letters, row numbers) or R1C1 (numeric row and column, often relative). See GRD-FX entries. |
| Formula | Cell content beginning with `=` that the engine evaluates. |
| Function | A named operation callable inside a formula (`SUM`, `XLOOKUP`). |
| Dynamic array / spill | A formula result with more than one value, displayed across adjacent cells (the spill range) from the anchor cell. |
| Implicit intersection | Legacy reduction of a range to a single value from the formula's row or column. Written with `@` in Excel 365. |
| Volatile function | A function that is recalculated on every recalculation, whether or not its inputs changed. |
| Named range / defined name | A workbook- or sheet-scoped name bound to a reference, constant or formula. |
| Structured reference | A reference to a table or its columns by name (Table1[Amount]). |
| Table (Grid) | A named, structured range with a header row and optional totals row. |
| Pivot table | A summary table computed from a source range by grouping and aggregating fields. |
| Conditional formatting | Formatting applied only when a rule evaluates to true for a cell. |
| Number format | A format code that controls how a numeric value is displayed without changing the value. |
| Serial date | A date stored as a number of days from an epoch (1900 or 1904 date system). |
| Style | A named bundle of formatting applied as one unit. |
| Section (Page) | A part of a document with its own page setup, headers and footers. |
| Field (Page) | A placeholder whose displayed result is computed (page number, date, TOC). |
| Track changes | Recording insertions, deletions and formatting changes as revisions that can be accepted or rejected. |
| Slide master / layout | Deck templates that define the placeholders, background and theme a slide inherits. |
| Placeholder | A predefined content box on a slide layout (title, body, picture). |
| Theme | A named set of colors, fonts and effects shared by a document. |
| Ribbon | The tabbed command area at the top of each editor window. Groups organize commands inside a tab. |
| Backstage / File view | The full-window view opened from the File tab for open, save, print, export and options. |
| OOXML | Office Open XML, ECMA-376 / ISO/IEC 29500: a ZIP package of XML parts. |
| Part | One XML or binary file inside an OOXML package, addressed by its path (xl/workbook.xml). |
| ODF | OpenDocument Format (OASIS/ISO 26300). OpenFormula is its formula language (ODF 1.3 Part 4). |
| Portable mode | Running from any folder or removable drive, with all state stored beside the executable or in a user-chosen folder. |
| Round-trip | Opening a file and saving it again without losing content that was not edited. |

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://support.microsoft.com/en-us/excel/functions/cubevalue-function
- https://support.microsoft.com/en-us/excel/functions/cubeset-function
- https://support.microsoft.com/en-us/excel/functions/webservice-function
- https://support.microsoft.com/en-us/excel/functions/filterxml-function
- https://support.microsoft.com/en-us/excel/functions/encodeurl-function
- https://support.microsoft.com/en-us/excel/functions/call-function
- https://support.microsoft.com/en-us/excel/functions/euroconvert-function
- https://support.microsoft.com/en-us/excel/functions/register-id-function
- https://ecma-international.org/publications-and-standards/standards/ecma-376/
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://support.microsoft.com/en-us/office/excel-specifications-and-limits-1672b34d-7043-467e-8e27-269d656771c3
