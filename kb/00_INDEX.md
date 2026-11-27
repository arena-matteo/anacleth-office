---
id: INDEX
title: Knowledge base index
app: all
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/01_scope-glossary.md, kb/90_handoff/feature-matrix.md, kb/90_handoff/open-questions.md]
sources_count: 2
---

# Knowledge base index

This knowledge base specifies the features, user tasks and screen layout of an offline, portable, cross-platform office suite: **Grid** (spreadsheet), **Page** (documents) and **Deck** (presentations). It contains no code and no technology choice. Start with `01_scope-glossary.md` (scope, tiers, ID scheme, schemas), then the app folders. `90_handoff/feature-matrix.md` lists every feature with its tier and dependencies, and `90_handoff/open-questions.md` lists every undecided point.

## File map

| File | Purpose | Entries |
|---|---|---|
| `01_scope-glossary.md` | Scope, out-of-scope list, tier definitions, ID scheme and glossary | 0 |
| `02_launcher-and-shell.md` | Launcher, recent files, settings, portable storage and window management | 28 |
| `10_grid/10_ui-layout.md` | Grid screen layout | 10 |
| `10_grid/11_cell-model-data-entry.md` | Grid cell model, data entry, number formats and sheets | 39 |
| `10_grid/12_formatting.md` | Grid formatting, cell styles, themes and conditional formatting | 29 |
| `10_grid/13_formula-engine.md` | Grid formula engine (grammar, references, errors, arrays, recalculation, dates) | 49 |
| `10_grid/14_functions/compatibility.md` | Compatibility functions | 41 |
| `10_grid/14_functions/database.md` | Database functions | 12 |
| `10_grid/14_functions/date-time.md` | Date and time functions | 25 |
| `10_grid/14_functions/dynamic-array-and-lambda.md` | Dynamic-array and LAMBDA functions (cross-reference) | 0 |
| `10_grid/14_functions/engineering-1.md` | Engineering functions, part 1 (BESSELI – IMABS) | 27 |
| `10_grid/14_functions/engineering-2.md` | Engineering functions, part 2 (IMAGINARY – OCT2HEX) | 27 |
| `10_grid/14_functions/financial-1.md` | Financial functions, part 1 (ACCRINT – NOMINAL) | 28 |
| `10_grid/14_functions/financial-2.md` | Financial functions, part 2 (NPER – YIELDMAT) | 27 |
| `10_grid/14_functions/information.md` | Information functions | 22 |
| `10_grid/14_functions/logical.md` | Logical functions | 19 |
| `10_grid/14_functions/lookup-reference.md` | Lookup and reference functions | 40 |
| `10_grid/14_functions/math-trig-1.md` | Math and trigonometry functions, part 1 (ABS – LOG10) | 41 |
| `10_grid/14_functions/math-trig-2.md` | Math and trigonometry functions, part 2 (MDETERM – TRUNC) | 42 |
| `10_grid/14_functions/statistical-1.md` | Statistical functions, part 1 (AVEDEV – FORECAST.ETS.SEASONALITY) | 38 |
| `10_grid/14_functions/statistical-2.md` | Statistical functions, part 2 (FORECAST.ETS.STAT – PERCENTILE.INC) | 37 |
| `10_grid/14_functions/statistical-3.md` | Statistical functions, part 3 (PERCENTRANK.EXC – Z.TEST) | 36 |
| `10_grid/14_functions/text.md` | Text functions | 42 |
| `10_grid/15_data-tools.md` | Grid data tools (sort, filter, tables, validation, find, outline, pivot tables) | 38 |
| `10_grid/16_charts.md` | Grid charts and sparklines | 27 |
| `10_grid/17_shortcuts.md` | Grid keyboard shortcuts | 16 |
| `10_grid/18_file-io.md` | Grid file input/output, page setup and print layout | 25 |
| `20_page/200_ui-layout.md` | Page screen layout | 13 |
| `20_page/201_text-and-paragraph.md` | Page text entry, character and paragraph formatting | 28 |
| `20_page/202_styles.md` | Page styles, themes and document defaults | 14 |
| `20_page/203_page-layout-sections.md` | Page page layout, sections, headers and footers | 15 |
| `20_page/204_tables.md` | Page tables | 14 |
| `20_page/205_images-shapes.md` | Page images, shapes and other objects | 19 |
| `20_page/206_lists.md` | Page bulleted, numbered and multilevel lists | 9 |
| `20_page/207_references.md` | Page references, fields, notes, links and mail merge | 16 |
| `20_page/208_review.md` | Page review: comments, tracked changes, compare, protection, proofing | 13 |
| `20_page/209_shortcuts.md` | Page keyboard shortcuts | 13 |
| `20_page/210_file-io.md` | Page file input/output | 16 |
| `30_deck/300_ui-layout.md` | Deck screen layout | 10 |
| `30_deck/301_slides-and-layouts.md` | Deck slides, layouts, sections and notes | 16 |
| `30_deck/302_masters-themes.md` | Deck slide masters, themes, templates, notes and handout masters | 12 |
| `30_deck/303_text-shapes-images.md` | Deck text, shapes, pictures and media | 16 |
| `30_deck/304_tables-charts.md` | Deck tables and charts | 10 |
| `30_deck/305_transitions-animations.md` | Deck transitions and animations | 11 |
| `30_deck/306_slideshow-presenter-view.md` | Deck slide show, presenter view and delivery | 12 |
| `30_deck/307_shortcuts.md` | Deck keyboard shortcuts | 12 |
| `30_deck/308_file-io.md` | Deck file input/output, export and printing | 12 |
| `40_cross-cutting.md` | Cross-cutting services (undo, clipboard, print, PDF, recovery, locale, accessibility, fonts, proofing, find, logging) | 47 |
| `90_handoff/feature-matrix.md` | Feature matrix | 0 |
| `90_handoff/open-questions.md` | Open questions for the Planner and product owner | 0 |

Entries are feature entries (`### ID — Name`) or, in `14_functions`, function entries (`### NAME`). Shared files have none.

## Feature tier counts per app

| App | MVP | V1 | V2 | OUT | Total |
|---|---|---|---|---|---|
| Shell | 15 | 11 | 2 | 0 | 28 |
| Cross-cutting | 23 | 16 | 8 | 0 | 47 |
| Grid | 130 | 63 | 37 | 3 | 233 |
| Page | 81 | 53 | 30 | 6 | 170 |
| Deck | 45 | 42 | 17 | 7 | 111 |
| **All** | 294 | 185 | 94 | 16 | 589 |

## Grid function counts per category

Counts are the entries in the official Microsoft "Excel functions by category" list, one entry per row. The Cube, Web and Add-in/Automation categories are OUT and listed by name in `01_scope-glossary.md` §2.1. `dynamic-array-and-lambda.md` is a cross-reference page with 0 entries of its own.

| Category | Files | Functions | Official total | MVP | V1 | V2 | OUT |
|---|---|---|---|---|---|---|---|
| compatibility | `10_grid/14_functions/compatibility.md` | 41 | 41 | 3 | 15 | 23 | 0 |
| database | `10_grid/14_functions/database.md` | 12 | 12 | 0 | 3 | 9 | 0 |
| date-time | `10_grid/14_functions/date-time.md` | 25 | 25 | 18 | 7 | 0 | 0 |
| dynamic-array-and-lambda | `10_grid/14_functions/dynamic-array-and-lambda.md` | 0 | 0 | 0 | 0 | 0 | 0 |
| engineering | `10_grid/14_functions/engineering-1.md`, `10_grid/14_functions/engineering-2.md` | 54 | 54 | 0 | 5 | 49 | 0 |
| financial | `10_grid/14_functions/financial-1.md`, `10_grid/14_functions/financial-2.md` | 55 | 55 | 7 | 16 | 32 | 0 |
| information | `10_grid/14_functions/information.md` | 22 | 22 | 8 | 11 | 2 | 1 |
| logical | `10_grid/14_functions/logical.md` | 19 | 19 | 10 | 3 | 6 | 0 |
| lookup-reference | `10_grid/14_functions/lookup-reference.md` | 40 | 40 | 16 | 17 | 5 | 2 |
| math-trig | `10_grid/14_functions/math-trig-1.md`, `10_grid/14_functions/math-trig-2.md` | 83 | 83 | 30 | 19 | 34 | 0 |
| statistical | `10_grid/14_functions/statistical-1.md`, `10_grid/14_functions/statistical-2.md`, `10_grid/14_functions/statistical-3.md` | 111 | 111 | 16 | 31 | 64 | 0 |
| text | `10_grid/14_functions/text.md` | 42 | 42 | 21 | 9 | 10 | 2 |
| **All** | | 504 | | 129 | 136 | 234 | 5 |

## Feature IDs by file

**`02_launcher-and-shell.md`** (28)

SHL-LCH-001, SHL-LCH-002, SHL-LCH-003, SHL-LCH-004, SHL-LCH-005, SHL-LCH-006, SHL-LCH-007, SHL-REC-001,
SHL-REC-002, SHL-REC-003, SHL-REC-004, SHL-REC-005, SHL-SET-001, SHL-SET-002, SHL-SET-003, SHL-SET-004,
SHL-SET-005, SHL-SET-006, SHL-SET-007, SHL-PRT-001, SHL-PRT-002, SHL-PRT-003, SHL-PRT-004, SHL-WIN-001,
SHL-WIN-002, SHL-WIN-003, SHL-WIN-004, SHL-WIN-005

**`10_grid/10_ui-layout.md`** (10)

GRD-UI-001, GRD-UI-002, GRD-UI-003, GRD-UI-004, GRD-UI-005, GRD-UI-006, GRD-UI-007, GRD-UI-008,
GRD-UI-009, GRD-UI-010

**`10_grid/11_cell-model-data-entry.md`** (39)

GRD-CEL-001, GRD-CEL-002, GRD-CEL-003, GRD-CEL-004, GRD-CEL-005, GRD-CEL-006, GRD-CEL-007, GRD-CEL-008,
GRD-CEL-009, GRD-CEL-010, GRD-CEL-011, GRD-CEL-012, GRD-CEL-013, GRD-CEL-014, GRD-CEL-015, GRD-CEL-016,
GRD-CEL-017, GRD-CEL-018, GRD-CEL-019, GRD-CEL-020, GRD-CEL-021, GRD-CEL-022, GRD-NUM-001, GRD-NUM-002,
GRD-NUM-003, GRD-NUM-004, GRD-NUM-005, GRD-NUM-006, GRD-NUM-007, GRD-SHT-001, GRD-SHT-002, GRD-SHT-003,
GRD-SHT-004, GRD-SHT-005, GRD-SHT-006, GRD-SHT-007, GRD-SHT-008, GRD-SHT-009, GRD-SHT-010

**`10_grid/12_formatting.md`** (29)

GRD-FMT-001, GRD-FMT-002, GRD-FMT-003, GRD-FMT-004, GRD-FMT-005, GRD-FMT-006, GRD-FMT-007, GRD-FMT-008,
GRD-FMT-009, GRD-FMT-010, GRD-FMT-011, GRD-FMT-012, GRD-FMT-013, GRD-FMT-014, GRD-FMT-015, GRD-FMT-016,
GRD-FMT-017, GRD-FMT-018, GRD-FMT-019, GRD-FMT-020, GRD-FMT-021, GRD-FMT-022, GRD-FMT-023, GRD-FMT-024,
GRD-FMT-025, GRD-FMT-026, GRD-FMT-027, GRD-FMT-028, GRD-FMT-029

**`10_grid/13_formula-engine.md`** (49)

GRD-FX-001, GRD-FX-002, GRD-FX-003, GRD-FX-004, GRD-FX-005, GRD-FX-006, GRD-FX-007, GRD-FX-008,
GRD-FX-009, GRD-FX-010, GRD-FX-011, GRD-FX-012, GRD-FX-013, GRD-FX-014, GRD-FX-015, GRD-FX-016,
GRD-FX-017, GRD-FX-019, GRD-FX-020, GRD-FX-021, GRD-FX-022, GRD-FX-023, GRD-FX-024, GRD-FX-025,
GRD-FX-026, GRD-FX-027, GRD-FX-028, GRD-FX-029, GRD-FX-030, GRD-FX-031, GRD-FX-032, GRD-FX-033,
GRD-FX-034, GRD-FX-035, GRD-FX-036, GRD-FX-037, GRD-FX-038, GRD-FX-039, GRD-FX-040, GRD-FX-041,
GRD-FX-042, GRD-FX-043, GRD-FX-044, GRD-FX-045, GRD-FX-046, GRD-FX-047, GRD-FX-048, GRD-FX-049,
GRD-FX-050

**`10_grid/15_data-tools.md`** (38)

GRD-DAT-001, GRD-DAT-002, GRD-DAT-003, GRD-DAT-004, GRD-DAT-005, GRD-DAT-006, GRD-DAT-007, GRD-DAT-008,
GRD-DAT-009, GRD-DAT-010, GRD-DAT-011, GRD-DAT-012, GRD-DAT-013, GRD-DAT-014, GRD-DAT-015, GRD-DAT-016,
GRD-DAT-017, GRD-DAT-018, GRD-DAT-019, GRD-DAT-020, GRD-TBL-001, GRD-TBL-002, GRD-TBL-003, GRD-TBL-004,
GRD-TBL-005, GRD-TBL-006, GRD-PVT-001, GRD-PVT-002, GRD-PVT-003, GRD-PVT-004, GRD-PVT-005, GRD-PVT-006,
GRD-PVT-007, GRD-PVT-008, GRD-PVT-009, GRD-PVT-010, GRD-PVT-011, GRD-PVT-012

**`10_grid/16_charts.md`** (27)

GRD-CHT-001, GRD-CHT-002, GRD-CHT-003, GRD-CHT-004, GRD-CHT-005, GRD-CHT-006, GRD-CHT-007, GRD-CHT-008,
GRD-CHT-009, GRD-CHT-010, GRD-CHT-011, GRD-CHT-012, GRD-CHT-013, GRD-CHT-014, GRD-CHT-015, GRD-CHT-016,
GRD-CHT-017, GRD-CHT-018, GRD-CHT-019, GRD-CHT-020, GRD-CHT-021, GRD-CHT-022, GRD-CHT-023, GRD-CHT-024,
GRD-CHT-025, GRD-CHT-026, GRD-CHT-027

**`10_grid/17_shortcuts.md`** (16)

GRD-KEY-001, GRD-KEY-002, GRD-KEY-003, GRD-KEY-004, GRD-KEY-005, GRD-KEY-006, GRD-KEY-007, GRD-KEY-008,
GRD-KEY-009, GRD-KEY-010, GRD-KEY-011, GRD-KEY-012, GRD-KEY-013, GRD-KEY-014, GRD-KEY-015, GRD-KEY-016

**`10_grid/18_file-io.md`** (25)

GRD-IO-001, GRD-IO-002, GRD-IO-003, GRD-IO-004, GRD-IO-005, GRD-IO-006, GRD-IO-007, GRD-IO-008,
GRD-IO-009, GRD-IO-010, GRD-IO-011, GRD-IO-012, GRD-IO-013, GRD-IO-014, GRD-IO-015, GRD-IO-016,
GRD-PGS-001, GRD-PGS-002, GRD-PGS-003, GRD-PGS-004, GRD-PGS-005, GRD-PGS-006, GRD-PGS-007, GRD-PGS-008,
GRD-PGS-009

**`20_page/200_ui-layout.md`** (13)

PAG-UI-001, PAG-UI-002, PAG-UI-003, PAG-UI-004, PAG-UI-005, PAG-UI-006, PAG-UI-007, PAG-UI-008,
PAG-UI-009, PAG-UI-010, PAG-UI-011, PAG-UI-012, PAG-UI-013

**`20_page/201_text-and-paragraph.md`** (28)

PAG-TXT-001, PAG-TXT-002, PAG-TXT-003, PAG-TXT-004, PAG-TXT-005, PAG-TXT-006, PAG-TXT-007, PAG-TXT-008,
PAG-TXT-009, PAG-TXT-010, PAG-TXT-011, PAG-TXT-012, PAG-TXT-013, PAG-TXT-014, PAG-TXT-015, PAG-TXT-016,
PAG-PAR-001, PAG-PAR-002, PAG-PAR-003, PAG-PAR-004, PAG-PAR-005, PAG-PAR-006, PAG-PAR-007, PAG-PAR-008,
PAG-PAR-009, PAG-PAR-010, PAG-PAR-011, PAG-PAR-012

**`20_page/202_styles.md`** (14)

PAG-STY-001, PAG-STY-002, PAG-STY-003, PAG-STY-004, PAG-STY-005, PAG-STY-006, PAG-STY-007, PAG-STY-008,
PAG-STY-009, PAG-STY-010, PAG-STY-011, PAG-STY-012, PAG-STY-013, PAG-STY-014

**`20_page/203_page-layout-sections.md`** (15)

PAG-LAY-001, PAG-LAY-002, PAG-LAY-003, PAG-LAY-004, PAG-LAY-005, PAG-LAY-006, PAG-LAY-007, PAG-LAY-008,
PAG-LAY-009, PAG-LAY-010, PAG-LAY-011, PAG-LAY-012, PAG-LAY-013, PAG-LAY-014, PAG-LAY-015

**`20_page/204_tables.md`** (14)

PAG-TBL-001, PAG-TBL-002, PAG-TBL-003, PAG-TBL-004, PAG-TBL-005, PAG-TBL-006, PAG-TBL-007, PAG-TBL-008,
PAG-TBL-009, PAG-TBL-010, PAG-TBL-011, PAG-TBL-012, PAG-TBL-013, PAG-TBL-014

**`20_page/205_images-shapes.md`** (19)

PAG-IMG-001, PAG-IMG-002, PAG-IMG-003, PAG-IMG-004, PAG-IMG-005, PAG-IMG-006, PAG-IMG-007, PAG-IMG-008,
PAG-IMG-009, PAG-IMG-010, PAG-IMG-011, PAG-IMG-012, PAG-IMG-013, PAG-IMG-014, PAG-IMG-015, PAG-IMG-016,
PAG-IMG-017, PAG-IMG-018, PAG-IMG-019

**`20_page/206_lists.md`** (9)

PAG-LST-001, PAG-LST-002, PAG-LST-003, PAG-LST-004, PAG-LST-005, PAG-LST-006, PAG-LST-007, PAG-LST-008,
PAG-LST-009

**`20_page/207_references.md`** (16)

PAG-REF-001, PAG-REF-002, PAG-REF-003, PAG-REF-004, PAG-REF-005, PAG-REF-006, PAG-REF-007, PAG-REF-008,
PAG-REF-009, PAG-REF-010, PAG-REF-011, PAG-REF-012, PAG-REF-013, PAG-REF-014, PAG-REF-015, PAG-REF-016

**`20_page/208_review.md`** (13)

PAG-REV-001, PAG-REV-002, PAG-REV-003, PAG-REV-004, PAG-REV-005, PAG-REV-006, PAG-REV-007, PAG-REV-008,
PAG-REV-009, PAG-REV-010, PAG-REV-011, PAG-REV-012, PAG-REV-013

**`20_page/209_shortcuts.md`** (13)

PAG-KEY-001, PAG-KEY-002, PAG-KEY-003, PAG-KEY-004, PAG-KEY-005, PAG-KEY-006, PAG-KEY-007, PAG-KEY-008,
PAG-KEY-009, PAG-KEY-010, PAG-KEY-011, PAG-KEY-012, PAG-KEY-013

**`20_page/210_file-io.md`** (16)

PAG-IO-001, PAG-IO-002, PAG-IO-003, PAG-IO-004, PAG-IO-005, PAG-IO-006, PAG-IO-007, PAG-IO-008,
PAG-IO-009, PAG-IO-010, PAG-IO-011, PAG-IO-012, PAG-IO-013, PAG-IO-014, PAG-IO-015, PAG-IO-016

**`30_deck/300_ui-layout.md`** (10)

DCK-UI-001, DCK-UI-002, DCK-UI-003, DCK-UI-004, DCK-UI-005, DCK-UI-006, DCK-UI-007, DCK-UI-008,
DCK-UI-009, DCK-UI-010

**`30_deck/301_slides-and-layouts.md`** (16)

DCK-SLD-001, DCK-SLD-002, DCK-SLD-003, DCK-SLD-004, DCK-SLD-005, DCK-SLD-006, DCK-SLD-007, DCK-SLD-008,
DCK-SLD-009, DCK-SLD-010, DCK-SLD-011, DCK-SLD-012, DCK-SLD-013, DCK-SLD-014, DCK-SLD-015, DCK-SLD-016

**`30_deck/302_masters-themes.md`** (12)

DCK-MST-001, DCK-MST-002, DCK-MST-003, DCK-MST-004, DCK-MST-005, DCK-MST-006, DCK-MST-007, DCK-MST-008,
DCK-MST-009, DCK-MST-010, DCK-MST-011, DCK-MST-012

**`30_deck/303_text-shapes-images.md`** (16)

DCK-OBJ-001, DCK-OBJ-002, DCK-OBJ-003, DCK-OBJ-004, DCK-OBJ-005, DCK-OBJ-006, DCK-OBJ-007, DCK-OBJ-008,
DCK-OBJ-009, DCK-OBJ-010, DCK-OBJ-011, DCK-OBJ-012, DCK-OBJ-013, DCK-OBJ-014, DCK-OBJ-015, DCK-OBJ-016

**`30_deck/304_tables-charts.md`** (10)

DCK-TBC-001, DCK-TBC-002, DCK-TBC-003, DCK-TBC-004, DCK-TBC-005, DCK-TBC-006, DCK-TBC-007, DCK-TBC-008,
DCK-TBC-009, DCK-TBC-010

**`30_deck/305_transitions-animations.md`** (11)

DCK-ANI-001, DCK-ANI-002, DCK-ANI-003, DCK-ANI-004, DCK-ANI-005, DCK-ANI-006, DCK-ANI-007, DCK-ANI-008,
DCK-ANI-009, DCK-ANI-010, DCK-ANI-011

**`30_deck/306_slideshow-presenter-view.md`** (12)

DCK-SHW-001, DCK-SHW-002, DCK-SHW-003, DCK-SHW-004, DCK-SHW-005, DCK-SHW-006, DCK-SHW-007, DCK-SHW-008,
DCK-SHW-009, DCK-SHW-010, DCK-SHW-011, DCK-SHW-012

**`30_deck/307_shortcuts.md`** (12)

DCK-KEY-001, DCK-KEY-002, DCK-KEY-003, DCK-KEY-004, DCK-KEY-005, DCK-KEY-006, DCK-KEY-007, DCK-KEY-008,
DCK-KEY-009, DCK-KEY-010, DCK-KEY-011, DCK-KEY-012

**`30_deck/308_file-io.md`** (12)

DCK-IO-001, DCK-IO-002, DCK-IO-003, DCK-IO-004, DCK-IO-005, DCK-IO-006, DCK-IO-007, DCK-IO-008,
DCK-IO-009, DCK-IO-010, DCK-IO-011, DCK-IO-012

**`40_cross-cutting.md`** (47)

XCT-UND-001, XCT-UND-002, XCT-UND-003, XCT-CLP-001, XCT-CLP-002, XCT-CLP-003, XCT-CLP-004, XCT-CLP-005,
XCT-CLP-006, XCT-PRN-001, XCT-PRN-002, XCT-PDF-001, XCT-PDF-002, XCT-PDF-003, XCT-PDF-004, XCT-PDF-005,
XCT-ASV-001, XCT-ASV-002, XCT-ASV-003, XCT-ASV-004, XCT-ASV-005, XCT-LOC-001, XCT-LOC-002, XCT-LOC-003,
XCT-LOC-004, XCT-LOC-005, XCT-LOC-006, XCT-LOC-007, XCT-LOC-008, XCT-ACC-001, XCT-ACC-002, XCT-ACC-003,
XCT-ACC-004, XCT-ACC-005, XCT-ACC-006, XCT-ACC-007, XCT-FNT-001, XCT-FNT-002, XCT-FNT-003, XCT-FNT-004,
XCT-FNT-005, XCT-SPL-001, XCT-SPL-002, XCT-FND-001, XCT-FND-002, XCT-LOG-001, XCT-LOG-002

## Sources
- https://support.microsoft.com/en-us/excel/excel-functions-by-category
- https://ecma-international.org/publications-and-standards/standards/ecma-376/
