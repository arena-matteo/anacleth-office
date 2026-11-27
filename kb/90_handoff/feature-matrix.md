---
id: MATRIX
title: Feature matrix
app: all
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/00_INDEX.md, kb/90_handoff/open-questions.md, kb/01_scope-glossary.md]
sources_count: 1
---

# Feature matrix

One row per feature ID defined in the knowledge base (589 rows). The table is generated from each entry's heading, `Tier` and `Depends on` fields. Names are shortened only by removing table-breaking characters. The OUT reasons and full details are in the linked file. Functions are listed separately in `kb/10_grid/14_functions/*` and are not features.

Tier totals per app:

| App | MVP | V1 | V2 | OUT | Total |
|---|---|---|---|---|---|
| Shell | 15 | 11 | 2 | 0 | 28 |
| Cross-cutting | 23 | 16 | 8 | 0 | 47 |
| Grid | 130 | 63 | 37 | 3 | 233 |
| Page | 81 | 53 | 30 | 6 | 170 |
| Deck | 45 | 42 | 17 | 7 | 111 |

## Matrix

| ID | Name | App | Tier | Depends on | File |
|---|---|---|---|---|---|
| SHL-LCH-001 | Launcher window | Shell | MVP | SHL-PRT-001, XCT-ACC-001 | 02_launcher-and-shell.md |
| SHL-LCH-002 | Create blank document | Shell | MVP | SHL-LCH-001 | 02_launcher-and-shell.md |
| SHL-LCH-003 | Open existing file | Shell | MVP | SHL-LCH-001 | 02_launcher-and-shell.md |
| SHL-LCH-004 | Open from command line / file association | Shell | V1 | SHL-LCH-003 | 02_launcher-and-shell.md |
| SHL-LCH-005 | Drag and drop to open | Shell | V1 | SHL-LCH-003 | 02_launcher-and-shell.md |
| SHL-LCH-006 | Skip the launcher on start | Shell | V1 | SHL-SET-001, SHL-LCH-002 | 02_launcher-and-shell.md |
| SHL-LCH-007 | Local templates | Shell | V2 | SHL-LCH-002, SHL-PRT-001 | 02_launcher-and-shell.md |
| SHL-PRT-001 | Portable data folder layout | Shell | MVP | none | 02_launcher-and-shell.md |
| SHL-PRT-002 | Choosing and falling back on a data folder | Shell | MVP | SHL-PRT-001 | 02_launcher-and-shell.md |
| SHL-PRT-003 | No traces outside chosen locations | Shell | MVP | SHL-PRT-001 | 02_launcher-and-shell.md |
| SHL-PRT-004 | Settings file | Shell | MVP | SHL-PRT-001 | 02_launcher-and-shell.md |
| SHL-REC-001 | Recent files list | Shell | MVP | SHL-PRT-001, SHL-LCH-003 | 02_launcher-and-shell.md |
| SHL-REC-002 | Pinned (favorite) files | Shell | V1 | SHL-REC-001 | 02_launcher-and-shell.md |
| SHL-REC-003 | Remove entries and clear the list | Shell | V1 | SHL-REC-001 | 02_launcher-and-shell.md |
| SHL-REC-004 | Recent list length and privacy | Shell | V1 | SHL-REC-001, SHL-SET-001 | 02_launcher-and-shell.md |
| SHL-REC-005 | Missing file handling | Shell | MVP | SHL-REC-001 | 02_launcher-and-shell.md |
| SHL-SET-001 | Settings dialog | Shell | MVP | SHL-PRT-004 | 02_launcher-and-shell.md |
| SHL-SET-002 | User name and initials | Shell | MVP | SHL-SET-001 | 02_launcher-and-shell.md |
| SHL-SET-003 | Default save folder | Shell | MVP | SHL-SET-001, SHL-PRT-001 | 02_launcher-and-shell.md |
| SHL-SET-004 | Default save format per editor | Shell | V1 | SHL-SET-001 | 02_launcher-and-shell.md |
| SHL-SET-005 | New-document defaults | Shell | V1 | SHL-SET-001, SHL-LCH-002 | 02_launcher-and-shell.md |
| SHL-SET-006 | Application color theme | Shell | V1 | SHL-SET-001 | 02_launcher-and-shell.md |
| SHL-SET-007 | UI language | Shell | V2 | SHL-SET-001, XCT-LOC-008 | 02_launcher-and-shell.md |
| SHL-WIN-001 | One window per document | Shell | MVP | SHL-LCH-002 | 02_launcher-and-shell.md |
| SHL-WIN-002 | Switch between open documents | Shell | V1 | SHL-WIN-001 | 02_launcher-and-shell.md |
| SHL-WIN-003 | Close with unsaved changes | Shell | MVP | SHL-WIN-001 | 02_launcher-and-shell.md |
| SHL-WIN-004 | Single running instance | Shell | V1 | SHL-LCH-004, SHL-PRT-002 | 02_launcher-and-shell.md |
| SHL-WIN-005 | About and third-party notices | Shell | MVP | SHL-LCH-001 | 02_launcher-and-shell.md |
| XCT-ACC-001 | Full keyboard operation | Cross-cutting | MVP | none | 40_cross-cutting.md |
| XCT-ACC-002 | Screen-reader support | Cross-cutting | V1 | XCT-ACC-001 | 40_cross-cutting.md |
| XCT-ACC-003 | High contrast and OS display settings | Cross-cutting | V1 | SHL-SET-006 | 40_cross-cutting.md |
| XCT-ACC-004 | Zoom | Cross-cutting | MVP | none | 40_cross-cutting.md |
| XCT-ACC-005 | Alternative text for objects | Cross-cutting | V1 | XCT-ACC-002 | 40_cross-cutting.md |
| XCT-ACC-006 | Accessibility checker | Cross-cutting | V2 | XCT-ACC-005 | 40_cross-cutting.md |
| XCT-ACC-007 | KeyTips on the ribbon | Cross-cutting | V1 | XCT-ACC-001 | 40_cross-cutting.md |
| XCT-ASV-001 | Periodic AutoRecover snapshots | Cross-cutting | MVP | SHL-PRT-001, SHL-SET-001 | 40_cross-cutting.md |
| XCT-ASV-002 | Document recovery after a crash | Cross-cutting | MVP | XCT-ASV-001 | 40_cross-cutting.md |
| XCT-ASV-003 | AutoRecover settings | Cross-cutting | V1 | XCT-ASV-001 | 40_cross-cutting.md |
| XCT-ASV-004 | Backup copy on save | Cross-cutting | V2 | XCT-ASV-001 | 40_cross-cutting.md |
| XCT-ASV-005 | Safe save | Cross-cutting | MVP | none | 40_cross-cutting.md |
| XCT-CLP-001 | Cut, copy and paste within an editor | Cross-cutting | MVP | XCT-UND-001 | 40_cross-cutting.md |
| XCT-CLP-002 | Interchange with other applications | Cross-cutting | MVP | XCT-CLP-001, XCT-LOC-001 | 40_cross-cutting.md |
| XCT-CLP-003 | Cross-editor paste (Grid → Page/Deck and back) | Cross-cutting | V1 | XCT-CLP-002 | 40_cross-cutting.md |
| XCT-CLP-004 | Paste options (keep formatting / text only) | Cross-cutting | MVP | XCT-CLP-001 | 40_cross-cutting.md |
| XCT-CLP-005 | Multi-item clipboard pane | Cross-cutting | V2 | XCT-CLP-002 | 40_cross-cutting.md |
| XCT-CLP-006 | Paste images | Cross-cutting | MVP | XCT-CLP-002 | 40_cross-cutting.md |
| XCT-FND-001 | Shared find/replace engine | Cross-cutting | MVP | XCT-UND-001 | 40_cross-cutting.md |
| XCT-FND-002 | Wildcards and special characters | Cross-cutting | V1 | XCT-FND-001 | 40_cross-cutting.md |
| XCT-FNT-001 | System font enumeration and font picker | Cross-cutting | MVP | none | 40_cross-cutting.md |
| XCT-FNT-002 | Missing-font substitution | Cross-cutting | MVP | XCT-FNT-001 | 40_cross-cutting.md |
| XCT-FNT-003 | Bundled fonts | Cross-cutting | MVP | XCT-FNT-001 | 40_cross-cutting.md |
| XCT-FNT-004 | Embedded fonts in documents | Cross-cutting | V2 | XCT-FNT-001 | 40_cross-cutting.md |
| XCT-FNT-005 | Font embedding in PDF export | Cross-cutting | MVP | XCT-FNT-001 | 40_cross-cutting.md |
| XCT-LOC-001 | Locale-aware parsing and display | Cross-cutting | MVP | none | 40_cross-cutting.md |
| XCT-LOC-002 | Override decimal and thousands separators | Cross-cutting | V1 | XCT-LOC-001, SHL-SET-001 | 40_cross-cutting.md |
| XCT-LOC-003 | Formula argument and array separators | Cross-cutting | MVP | XCT-LOC-001, GRD-FX-001 | 40_cross-cutting.md |
| XCT-LOC-004 | Localized function names | Cross-cutting | V2 | XCT-LOC-003, XCT-LOC-008 | 40_cross-cutting.md |
| XCT-LOC-005 | Invariant storage of locale-dependent content | Cross-cutting | MVP | XCT-LOC-001 | 40_cross-cutting.md |
| XCT-LOC-006 | Right-to-left and complex scripts | Cross-cutting | V2 | XCT-FNT-001 | 40_cross-cutting.md |
| XCT-LOC-007 | Input method editors (IME) | Cross-cutting | V1 | XCT-FNT-001 | 40_cross-cutting.md |
| XCT-LOC-008 | Translatable UI strings | Cross-cutting | V1 | none | 40_cross-cutting.md |
| XCT-LOG-001 | Diagnostic log files | Cross-cutting | MVP | SHL-PRT-001 | 40_cross-cutting.md |
| XCT-LOG-002 | Log settings and access | Cross-cutting | MVP | XCT-LOG-001, SHL-SET-001 | 40_cross-cutting.md |
| XCT-PDF-001 | Export to PDF | Cross-cutting | MVP | XCT-PRN-001, XCT-FNT-005 | 40_cross-cutting.md |
| XCT-PDF-002 | PDF options: range and content | Cross-cutting | V1 | XCT-PDF-001 | 40_cross-cutting.md |
| XCT-PDF-003 | PDF bookmarks from headings | Cross-cutting | V1 | XCT-PDF-002 | 40_cross-cutting.md |
| XCT-PDF-004 | Tagged (accessible) PDF | Cross-cutting | V2 | XCT-PDF-002, XCT-ACC-005 | 40_cross-cutting.md |
| XCT-PDF-005 | PDF/A archival output | Cross-cutting | V2 | XCT-PDF-002 | 40_cross-cutting.md |
| XCT-PRN-001 | Print view with preview | Cross-cutting | MVP | XCT-FNT-001 | 40_cross-cutting.md |
| XCT-PRN-002 | Printer selection and properties | Cross-cutting | MVP | XCT-PRN-001 | 40_cross-cutting.md |
| XCT-SPL-001 | Spelling check with offline dictionaries | Cross-cutting | V1 | SHL-PRT-001 | 40_cross-cutting.md |
| XCT-SPL-002 | AutoCorrect | Cross-cutting | V1 | XCT-UND-001 | 40_cross-cutting.md |
| XCT-UND-001 | Multi-level undo and redo | Cross-cutting | MVP | none | 40_cross-cutting.md |
| XCT-UND-002 | Undo/redo history list | Cross-cutting | V1 | XCT-UND-001 | 40_cross-cutting.md |
| XCT-UND-003 | Repeat last action | Cross-cutting | V1 | XCT-UND-001 | 40_cross-cutting.md |
| GRD-UI-001 | Main window and grid view | Grid | MVP | SHL-WIN-001 | 10_grid/10_ui-layout.md |
| GRD-UI-002 | Ribbon | Grid | MVP | GRD-UI-001 | 10_grid/10_ui-layout.md |
| GRD-UI-003 | Formula bar and Name Box | Grid | MVP | GRD-UI-001, GRD-CEL-001 | 10_grid/10_ui-layout.md |
| GRD-UI-004 | Sheet tab bar | Grid | MVP | GRD-SHT-001 | 10_grid/10_ui-layout.md |
| GRD-UI-005 | Status bar | Grid | MVP | GRD-UI-001 | 10_grid/10_ui-layout.md |
| GRD-UI-006 | Zoom | Grid | MVP | XCT-ACC-004 | 10_grid/10_ui-layout.md |
| GRD-UI-007 | Show group on the View tab | Grid | MVP | GRD-FMT-019, GRD-UI-003 | 10_grid/10_ui-layout.md |
| GRD-UI-008 | Format Cells dialog layout | Grid | MVP | GRD-FMT-014 | 10_grid/10_ui-layout.md |
| GRD-UI-009 | Insert Function dialog layout | Grid | MVP | GRD-FX-044, GRD-UI-003 | 10_grid/10_ui-layout.md |
| GRD-UI-010 | Conditional Formatting Rules Manager layout | Grid | MVP | GRD-FMT-027 | 10_grid/10_ui-layout.md |
| GRD-CEL-001 | Cell value types | Grid | MVP | none | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-002 | Typing into cells and committing | Grid | MVP | GRD-CEL-001, GRD-CEL-003 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-003 | Input parsing (automatic typing) | Grid | MVP | XCT-LOC-001, GRD-NUM-006 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-004 | Edit mode | Grid | MVP | GRD-CEL-002 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-005 | AutoComplete for cell values | Grid | V1 | GRD-CEL-002 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-006 | Selection model | Grid | MVP | none | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-007 | Navigation and Go To | Grid | MVP | GRD-CEL-006 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-008 | Fill handle (AutoFill) | Grid | MVP | GRD-CEL-006, GRD-FX-010 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-009 | AutoFill options button | Grid | V1 | GRD-CEL-008 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-010 | Fill Down/Right/Up/Left | Grid | MVP | GRD-CEL-006 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-011 | Series dialog | Grid | V1 | GRD-CEL-008 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-012 | Custom lists | Grid | V2 | GRD-CEL-008, SHL-SET-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-013 | Flash Fill | Grid | V2 | GRD-CEL-002 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-014 | Cut, copy and paste of cells | Grid | MVP | XCT-CLP-001, GRD-FX-011 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-015 | Paste Special | Grid | MVP | GRD-CEL-014 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-016 | Paste Special operations and Paste Link | Grid | V1 | GRD-CEL-015 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-017 | Insert and delete cells, rows and columns | Grid | MVP | GRD-FX-011 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-018 | Drag-and-drop move and copy | Grid | V1 | GRD-CEL-014 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-019 | Clear commands | Grid | MVP | GRD-CEL-006 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-020 | Notes (cell annotations) | Grid | V1 | GRD-CEL-001, SHL-SET-002 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-021 | Threaded comments (local) | Grid | V2 | GRD-CEL-020 | 10_grid/11_cell-model-data-entry.md |
| GRD-CEL-022 | Hyperlinks in cells | Grid | V1 | GRD-CEL-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-NUM-001 | Built-in number-format categories | Grid | MVP | GRD-CEL-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-NUM-002 | General format display rules | Grid | MVP | GRD-NUM-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-NUM-003 | Custom number-format grammar | Grid | MVP | GRD-NUM-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-NUM-004 | Date and time format codes | Grid | MVP | GRD-NUM-003, GRD-FX-039 | 10_grid/11_cell-model-data-entry.md |
| GRD-NUM-005 | Quick number-format buttons | Grid | MVP | GRD-NUM-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-NUM-006 | Formats applied automatically on entry | Grid | MVP | GRD-NUM-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-NUM-007 | Text format and numbers stored as text | Grid | V1 | GRD-NUM-001, GRD-FX-045 | 10_grid/11_cell-model-data-entry.md |
| GRD-SHT-001 | Workbook sheets: insert and delete | Grid | MVP | none | 10_grid/11_cell-model-data-entry.md |
| GRD-SHT-002 | Rename sheets | Grid | MVP | GRD-SHT-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-SHT-003 | Move and copy sheets | Grid | MVP | GRD-SHT-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-SHT-004 | Hide and unhide sheets | Grid | V1 | GRD-SHT-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-SHT-005 | Tab color | Grid | V1 | GRD-SHT-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-SHT-006 | Grouped sheets | Grid | V2 | GRD-SHT-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-SHT-007 | Sheet navigation | Grid | MVP | GRD-SHT-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-SHT-008 | Chart sheets | Grid | V2 | GRD-SHT-001, GRD-CHT-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-SHT-009 | Protect sheet | Grid | V1 | GRD-SHT-001, GRD-FMT-010 | 10_grid/11_cell-model-data-entry.md |
| GRD-SHT-010 | Protect workbook structure | Grid | V1 | GRD-SHT-001 | 10_grid/11_cell-model-data-entry.md |
| GRD-FMT-001 | Font formatting | Grid | MVP | XCT-FNT-001 | 10_grid/12_formatting.md |
| GRD-FMT-002 | Rich text inside a cell | Grid | V1 | GRD-FMT-001, GRD-CEL-001 | 10_grid/12_formatting.md |
| GRD-FMT-003 | Solid fill (cell shading) | Grid | MVP | GRD-FMT-014 | 10_grid/12_formatting.md |
| GRD-FMT-004 | Pattern and gradient fills | Grid | V2 | GRD-FMT-003 | 10_grid/12_formatting.md |
| GRD-FMT-005 | Borders | Grid | MVP | GRD-FMT-014 | 10_grid/12_formatting.md |
| GRD-FMT-006 | Alignment and indent | Grid | MVP | GRD-FMT-014 | 10_grid/12_formatting.md |
| GRD-FMT-007 | Wrap text and shrink to fit | Grid | MVP | GRD-FMT-006 | 10_grid/12_formatting.md |
| GRD-FMT-008 | Text orientation | Grid | V1 | GRD-FMT-006 | 10_grid/12_formatting.md |
| GRD-FMT-009 | Merge and unmerge cells | Grid | MVP | GRD-CEL-006 | 10_grid/12_formatting.md |
| GRD-FMT-010 | Cell protection attributes (Locked, Hidden) | Grid | V1 | GRD-FMT-014 | 10_grid/12_formatting.md |
| GRD-FMT-011 | Column width and row height | Grid | MVP | XCT-FNT-001 | 10_grid/12_formatting.md |
| GRD-FMT-012 | Hide and unhide rows and columns | Grid | MVP | GRD-FMT-011 | 10_grid/12_formatting.md |
| GRD-FMT-013 | Format Painter | Grid | MVP | GRD-FMT-014 | 10_grid/12_formatting.md |
| GRD-FMT-014 | Format Cells dialog | Grid | MVP | GRD-CEL-006 | 10_grid/12_formatting.md |
| GRD-FMT-015 | Normal style and default formatting | Grid | MVP | GRD-FMT-001 | 10_grid/12_formatting.md |
| GRD-FMT-016 | Cell styles gallery | Grid | V1 | GRD-FMT-015 | 10_grid/12_formatting.md |
| GRD-FMT-017 | Theme colors and fonts (rendering) | Grid | MVP | XCT-FNT-001 | 10_grid/12_formatting.md |
| GRD-FMT-018 | Change and customize the theme | Grid | V1 | GRD-FMT-017 | 10_grid/12_formatting.md |
| GRD-FMT-019 | Gridlines and sheet display options | Grid | MVP | none | 10_grid/12_formatting.md |
| GRD-FMT-020 | Conditional formatting rule engine | Grid | MVP | GRD-FX-034, GRD-FMT-014 | 10_grid/12_formatting.md |
| GRD-FMT-021 | Highlight cells rules | Grid | MVP | GRD-FMT-020 | 10_grid/12_formatting.md |
| GRD-FMT-022 | Top/bottom and average rules | Grid | V1 | GRD-FMT-020 | 10_grid/12_formatting.md |
| GRD-FMT-023 | Data bars | Grid | V1 | GRD-FMT-020 | 10_grid/12_formatting.md |
| GRD-FMT-024 | Color scales | Grid | V1 | GRD-FMT-020 | 10_grid/12_formatting.md |
| GRD-FMT-025 | Icon sets | Grid | V1 | GRD-FMT-020 | 10_grid/12_formatting.md |
| GRD-FMT-026 | Formula-based rules | Grid | MVP | GRD-FMT-020, GRD-FX-010 | 10_grid/12_formatting.md |
| GRD-FMT-027 | Conditional Formatting Rules Manager | Grid | MVP | GRD-FMT-020 | 10_grid/12_formatting.md |
| GRD-FMT-028 | Clear conditional formatting | Grid | MVP | GRD-FMT-020 | 10_grid/12_formatting.md |
| GRD-FMT-029 | Sheet background picture | Grid | V2 | GRD-FMT-019 | 10_grid/12_formatting.md |
| GRD-FX-001 | Formula entry and storage form | Grid | MVP | GRD-CEL-001 | 10_grid/13_formula-engine.md |
| GRD-FX-002 | Literals and constants | Grid | MVP | GRD-FX-001 | 10_grid/13_formula-engine.md |
| GRD-FX-003 | Arithmetic operators | Grid | MVP | GRD-FX-008 | 10_grid/13_formula-engine.md |
| GRD-FX-004 | Comparison operators | Grid | MVP | GRD-FX-008 | 10_grid/13_formula-engine.md |
| GRD-FX-005 | Text concatenation operator | Grid | MVP | GRD-FX-008 | 10_grid/13_formula-engine.md |
| GRD-FX-006 | Reference operators: range, union, intersection | Grid | MVP | GRD-FX-009 | 10_grid/13_formula-engine.md |
| GRD-FX-007 | Operator precedence | Grid | MVP | GRD-FX-003, GRD-FX-004, GRD-FX-005, GRD-FX-006 | 10_grid/13_formula-engine.md |
| GRD-FX-008 | Type coercion | Grid | MVP | XCT-LOC-001 | 10_grid/13_formula-engine.md |
| GRD-FX-009 | A1 references and sheet qualification | Grid | MVP | GRD-FX-001, GRD-SHT-001 | 10_grid/13_formula-engine.md |
| GRD-FX-010 | Relative, absolute and mixed references | Grid | MVP | GRD-FX-009 | 10_grid/13_formula-engine.md |
| GRD-FX-011 | Reference adjustment on structural edits | Grid | MVP | GRD-FX-010 | 10_grid/13_formula-engine.md |
| GRD-FX-012 | R1C1 reference style | Grid | V2 | GRD-FX-010 | 10_grid/13_formula-engine.md |
| GRD-FX-013 | 3-D references | Grid | V1 | GRD-FX-009, GRD-SHT-001 | 10_grid/13_formula-engine.md |
| GRD-FX-014 | Defined names (named ranges, constants, formulas) | Grid | MVP | GRD-FX-009 | 10_grid/13_formula-engine.md |
| GRD-FX-015 | Name Manager and name tools | Grid | V1 | GRD-FX-014 | 10_grid/13_formula-engine.md |
| GRD-FX-016 | Structured references to tables | Grid | MVP | GRD-FX-014, GRD-TBL-001 | 10_grid/13_formula-engine.md |
| GRD-FX-017 | External workbook references | Grid | V2 | GRD-FX-009, GRD-IO-001 | 10_grid/13_formula-engine.md |
| GRD-FX-019 | #DIV/0! | Grid | MVP | GRD-FX-003 | 10_grid/13_formula-engine.md |
| GRD-FX-020 | #N/A | Grid | MVP | GRD-FX-001 | 10_grid/13_formula-engine.md |
| GRD-FX-021 | #NAME? | Grid | MVP | GRD-FX-014, GRD-FX-041 | 10_grid/13_formula-engine.md |
| GRD-FX-022 | #NULL! | Grid | MVP | GRD-FX-006 | 10_grid/13_formula-engine.md |
| GRD-FX-023 | #NUM! | Grid | MVP | GRD-FX-037 | 10_grid/13_formula-engine.md |
| GRD-FX-024 | #REF! | Grid | MVP | GRD-FX-011 | 10_grid/13_formula-engine.md |
| GRD-FX-025 | #VALUE! | Grid | MVP | GRD-FX-008 | 10_grid/13_formula-engine.md |
| GRD-FX-026 | #SPILL! | Grid | MVP | GRD-FX-030 | 10_grid/13_formula-engine.md |
| GRD-FX-027 | #CALC! | Grid | MVP | GRD-FX-030 | 10_grid/13_formula-engine.md |
| GRD-FX-028 | Other error values in received files | Grid | MVP | GRD-IO-001 | 10_grid/13_formula-engine.md |
| GRD-FX-029 | Implicit intersection and the @ operator | Grid | MVP | GRD-FX-030 | 10_grid/13_formula-engine.md |
| GRD-FX-030 | Dynamic arrays and spilling | Grid | MVP | GRD-FX-034 | 10_grid/13_formula-engine.md |
| GRD-FX-031 | Array evaluation (lifting) | Grid | MVP | GRD-FX-030 | 10_grid/13_formula-engine.md |
| GRD-FX-032 | Legacy array formulas (Ctrl+Shift+Enter) | Grid | MVP | GRD-FX-031 | 10_grid/13_formula-engine.md |
| GRD-FX-033 | Array constants | Grid | MVP | GRD-FX-002 | 10_grid/13_formula-engine.md |
| GRD-FX-034 | Dependency graph and recalculation model | Grid | MVP | GRD-FX-001 | 10_grid/13_formula-engine.md |
| GRD-FX-035 | Volatile functions | Grid | MVP | GRD-FX-034 | 10_grid/13_formula-engine.md |
| GRD-FX-036 | Circular references and iterative calculation | Grid | MVP | GRD-FX-034 | 10_grid/13_formula-engine.md |
| GRD-FX-037 | Numeric precision and limits | Grid | MVP | none | 10_grid/13_formula-engine.md |
| GRD-FX-038 | Precision as displayed | Grid | V2 | GRD-FX-037 | 10_grid/13_formula-engine.md |
| GRD-FX-039 | Date serial numbers (1900 system) and the 1900 leap-year compatibility rule | Grid | MVP | GRD-FX-037 | 10_grid/13_formula-engine.md |
| GRD-FX-040 | 1904 date system | Grid | MVP | GRD-FX-039 | 10_grid/13_formula-engine.md |
| GRD-FX-041 | Formula limits and function-name resolution | Grid | MVP | GRD-FX-001 | 10_grid/13_formula-engine.md |
| GRD-FX-042 | Formula AutoComplete | Grid | V1 | GRD-FX-041 | 10_grid/13_formula-engine.md |
| GRD-FX-043 | Function argument tooltip | Grid | V1 | GRD-FX-042 | 10_grid/13_formula-engine.md |
| GRD-FX-044 | Insert Function dialog and Function Arguments dialog | Grid | MVP | GRD-FX-041 | 10_grid/13_formula-engine.md |
| GRD-FX-045 | Formula auditing tools | Grid | V1 | GRD-FX-034 | 10_grid/13_formula-engine.md |
| GRD-FX-046 | LAMBDA and LET evaluation model | Grid | V1 | GRD-FX-014, GRD-FX-030 | 10_grid/13_formula-engine.md |
| GRD-FX-047 | Calculation on load and cached values | Grid | MVP | GRD-FX-034, GRD-IO-001 | 10_grid/13_formula-engine.md |
| GRD-FX-048 | Multi-threaded calculation | Grid | V2 | GRD-FX-034 | 10_grid/13_formula-engine.md |
| GRD-FX-049 | What-If data tables | Grid | V2 | GRD-FX-034 | 10_grid/13_formula-engine.md |
| GRD-FX-050 | Goal Seek and Solver | Grid | V2 | GRD-FX-034 | 10_grid/13_formula-engine.md |
| GRD-DAT-001 | Quick sort | Grid | MVP | GRD-DAT-003 | 10_grid/15_data-tools.md |
| GRD-DAT-002 | Custom sort dialog | Grid | V1 | GRD-DAT-001 | 10_grid/15_data-tools.md |
| GRD-DAT-003 | Sort order rules | Grid | MVP | none | 10_grid/15_data-tools.md |
| GRD-DAT-004 | AutoFilter | Grid | MVP | GRD-DAT-003 | 10_grid/15_data-tools.md |
| GRD-DAT-005 | Number, text and custom filters | Grid | MVP | GRD-DAT-004 | 10_grid/15_data-tools.md |
| GRD-DAT-006 | Date, color and top-N filters | Grid | V1 | GRD-DAT-005 | 10_grid/15_data-tools.md |
| GRD-DAT-007 | Clear and reapply filters | Grid | MVP | GRD-DAT-004 | 10_grid/15_data-tools.md |
| GRD-DAT-008 | Advanced Filter | Grid | V2 | GRD-DAT-004 | 10_grid/15_data-tools.md |
| GRD-DAT-009 | Remove Duplicates | Grid | V1 | GRD-CEL-017 | 10_grid/15_data-tools.md |
| GRD-DAT-010 | Text to Columns | Grid | V1 | GRD-CEL-003 | 10_grid/15_data-tools.md |
| GRD-DAT-011 | Validation rules and drop-down lists | Grid | MVP | GRD-FX-001 | 10_grid/15_data-tools.md |
| GRD-DAT-012 | Input message and error alert | Grid | V1 | GRD-DAT-011 | 10_grid/15_data-tools.md |
| GRD-DAT-013 | Circle invalid data | Grid | V2 | GRD-DAT-011 | 10_grid/15_data-tools.md |
| GRD-DAT-014 | Grid find and replace | Grid | MVP | XCT-FND-001 | 10_grid/15_data-tools.md |
| GRD-DAT-015 | Freeze panes | Grid | MVP | GRD-UI-001 | 10_grid/15_data-tools.md |
| GRD-DAT-016 | Split panes | Grid | V1 | GRD-UI-001 | 10_grid/15_data-tools.md |
| GRD-DAT-017 | Group and outline rows and columns | Grid | V1 | GRD-FMT-012 | 10_grid/15_data-tools.md |
| GRD-DAT-018 | Subtotal command | Grid | V1 | GRD-DAT-017 | 10_grid/15_data-tools.md |
| GRD-DAT-019 | Multiple windows on one workbook | Grid | V2 | SHL-WIN-001 | 10_grid/15_data-tools.md |
| GRD-DAT-020 | Consolidate | Grid | V2 | GRD-FX-013 | 10_grid/15_data-tools.md |
| GRD-PVT-001 | Display and preserve pivot tables from files | Grid | MVP | GRD-IO-001 | 10_grid/15_data-tools.md |
| GRD-PVT-002 | Create a pivot table | Grid | V1 | GRD-PVT-001 | 10_grid/15_data-tools.md |
| GRD-PVT-003 | PivotTable Fields pane | Grid | V1 | GRD-PVT-002 | 10_grid/15_data-tools.md |
| GRD-PVT-004 | Value field settings | Grid | V1 | GRD-PVT-003 | 10_grid/15_data-tools.md |
| GRD-PVT-005 | Refresh | Grid | V1 | GRD-PVT-002 | 10_grid/15_data-tools.md |
| GRD-PVT-006 | Pivot layout and design | Grid | V2 | GRD-PVT-003 | 10_grid/15_data-tools.md |
| GRD-PVT-007 | Sort and filter in pivots | Grid | V1 | GRD-PVT-003 | 10_grid/15_data-tools.md |
| GRD-PVT-008 | Grouping in pivots | Grid | V2 | GRD-PVT-003 | 10_grid/15_data-tools.md |
| GRD-PVT-009 | Calculated fields and items | Grid | V2 | GRD-PVT-004 | 10_grid/15_data-tools.md |
| GRD-PVT-010 | Slicers and timelines for pivots | Grid | V2 | GRD-PVT-007, GRD-TBL-006 | 10_grid/15_data-tools.md |
| GRD-PVT-011 | PivotCharts | Grid | V2 | GRD-PVT-003, GRD-CHT-001 | 10_grid/15_data-tools.md |
| GRD-PVT-012 | Data-model, external and OLAP pivots | Grid | OUT | GRD-PVT-001 | 10_grid/15_data-tools.md |
| GRD-TBL-001 | Create table (structured range) | Grid | MVP | GRD-DAT-004, GRD-CEL-006 | 10_grid/15_data-tools.md |
| GRD-TBL-002 | Table styles and style options | Grid | MVP | GRD-TBL-001, GRD-FMT-017 | 10_grid/15_data-tools.md |
| GRD-TBL-003 | Calculated columns | Grid | V1 | GRD-TBL-001, GRD-FX-016 | 10_grid/15_data-tools.md |
| GRD-TBL-004 | Total row | Grid | V1 | GRD-TBL-001 | 10_grid/15_data-tools.md |
| GRD-TBL-005 | Resize and convert table | Grid | V1 | GRD-TBL-001 | 10_grid/15_data-tools.md |
| GRD-TBL-006 | Slicers for tables | Grid | V2 | GRD-TBL-001 | 10_grid/15_data-tools.md |
| GRD-CHT-001 | Insert a chart | Grid | MVP | GRD-CHT-002, GRD-CHT-023 | 10_grid/16_charts.md |
| GRD-CHT-002 | Chart data binding | Grid | MVP | GRD-FX-034 | 10_grid/16_charts.md |
| GRD-CHT-003 | Select Data Source dialog | Grid | V1 | GRD-CHT-002 | 10_grid/16_charts.md |
| GRD-CHT-004 | Hidden data, empty cells and #N/A | Grid | V1 | GRD-CHT-002 | 10_grid/16_charts.md |
| GRD-CHT-005 | Column and bar charts | Grid | MVP | GRD-CHT-001 | 10_grid/16_charts.md |
| GRD-CHT-006 | Line charts | Grid | MVP | GRD-CHT-001 | 10_grid/16_charts.md |
| GRD-CHT-007 | Pie and doughnut charts | Grid | MVP | GRD-CHT-001 | 10_grid/16_charts.md |
| GRD-CHT-008 | Area charts | Grid | V1 | GRD-CHT-001 | 10_grid/16_charts.md |
| GRD-CHT-009 | XY scatter and bubble charts | Grid | V1 | GRD-CHT-001 | 10_grid/16_charts.md |
| GRD-CHT-010 | Stock charts | Grid | V2 | GRD-CHT-006 | 10_grid/16_charts.md |
| GRD-CHT-011 | Surface charts | Grid | V2 | GRD-CHT-001 | 10_grid/16_charts.md |
| GRD-CHT-012 | Radar charts | Grid | V2 | GRD-CHT-001 | 10_grid/16_charts.md |
| GRD-CHT-013 | Combo charts and secondary axis | Grid | V1 | GRD-CHT-005, GRD-CHT-006 | 10_grid/16_charts.md |
| GRD-CHT-014 | Treemap and sunburst charts | Grid | V2 | GRD-CHT-001 | 10_grid/16_charts.md |
| GRD-CHT-015 | Statistical charts: histogram, Pareto, box and whisker | Grid | V2 | GRD-CHT-001 | 10_grid/16_charts.md |
| GRD-CHT-016 | Waterfall and funnel charts | Grid | V2 | GRD-CHT-001 | 10_grid/16_charts.md |
| GRD-CHT-017 | Map charts | Grid | OUT | GRD-CHT-001 | 10_grid/16_charts.md |
| GRD-CHT-018 | Chart elements and quick layouts | Grid | MVP | GRD-CHT-001 | 10_grid/16_charts.md |
| GRD-CHT-019 | Axis options | Grid | V1 | GRD-CHT-018 | 10_grid/16_charts.md |
| GRD-CHT-020 | Trendlines | Grid | V1 | GRD-CHT-018 | 10_grid/16_charts.md |
| GRD-CHT-021 | Error bars | Grid | V2 | GRD-CHT-018 | 10_grid/16_charts.md |
| GRD-CHT-022 | Chart styles, colors and element formatting | Grid | V1 | GRD-CHT-001, GRD-FMT-017 | 10_grid/16_charts.md |
| GRD-CHT-023 | Move, resize and copy charts | Grid | MVP | GRD-SHT-001 | 10_grid/16_charts.md |
| GRD-CHT-024 | Chart round-trip fidelity | Grid | MVP | GRD-IO-001 | 10_grid/16_charts.md |
| GRD-CHT-025 | Chart templates | Grid | V2 | GRD-CHT-022, SHL-PRT-001 | 10_grid/16_charts.md |
| GRD-CHT-026 | Sparklines | Grid | V1 | GRD-CHT-002 | 10_grid/16_charts.md |
| GRD-CHT-027 | Sparkline axis options | Grid | V2 | GRD-CHT-026 | 10_grid/16_charts.md |
| GRD-KEY-001 | Shortcut model and platform mapping | Grid | MVP | XCT-ACC-001 | 10_grid/17_shortcuts.md |
| GRD-KEY-002 | File and window commands | Grid | MVP | GRD-KEY-001, SHL-WIN-003, GRD-IO-002 | 10_grid/17_shortcuts.md |
| GRD-KEY-003 | Undo, redo, repeat, clipboard | Grid | MVP | XCT-UND-001, GRD-CEL-014, GRD-CEL-015 | 10_grid/17_shortcuts.md |
| GRD-KEY-004 | Moving around the sheet | Grid | MVP | GRD-CEL-007, GRD-SHT-007 | 10_grid/17_shortcuts.md |
| GRD-KEY-005 | Selection | Grid | MVP | GRD-CEL-006 | 10_grid/17_shortcuts.md |
| GRD-KEY-006 | Entering and editing cells | Grid | MVP | GRD-CEL-002, GRD-CEL-004 | 10_grid/17_shortcuts.md |
| GRD-KEY-007 | Structure: cells, rows, columns, sheets | Grid | MVP | GRD-CEL-017, GRD-SHT-001 | 10_grid/17_shortcuts.md |
| GRD-KEY-008 | Character and cell formatting | Grid | MVP | GRD-FMT-001, GRD-FMT-014 | 10_grid/17_shortcuts.md |
| GRD-KEY-009 | Number format shortcuts | Grid | V1 | GRD-NUM-005 | 10_grid/17_shortcuts.md |
| GRD-KEY-010 | Formulas | Grid | MVP | GRD-FX-001, GRD-FX-044 | 10_grid/17_shortcuts.md |
| GRD-KEY-011 | Calculation | Grid | MVP | GRD-FX-034 | 10_grid/17_shortcuts.md |
| GRD-KEY-012 | Data, tables, notes and links | Grid | MVP | GRD-TBL-001, GRD-DAT-004, GRD-DAT-014 | 10_grid/17_shortcuts.md |
| GRD-KEY-013 | Charts and objects | Grid | MVP | GRD-CHT-001 | 10_grid/17_shortcuts.md |
| GRD-KEY-014 | Ribbon, panes, menus and zoom | Grid | MVP | GRD-UI-002, XCT-ACC-001 | 10_grid/17_shortcuts.md |
| GRD-KEY-015 | Custom key bindings | Grid | V2 | GRD-KEY-001, SHL-PRT-004 | 10_grid/17_shortcuts.md |
| GRD-KEY-016 | Shortcuts for excluded features | Grid | OUT | GRD-KEY-001 | 10_grid/17_shortcuts.md |
| GRD-IO-001 | Open .xlsx workbooks | Grid | MVP | SHL-LCH-003 | 10_grid/18_file-io.md |
| GRD-IO-002 | Save .xlsx workbooks | Grid | MVP | GRD-IO-001, XCT-ASV-005 | 10_grid/18_file-io.md |
| GRD-IO-003 | Preservation of unsupported content | Grid | MVP | GRD-IO-001 | 10_grid/18_file-io.md |
| GRD-IO-004 | Macro-enabled workbooks (.xlsm, .xltm) | Grid | MVP | GRD-IO-003 | 10_grid/18_file-io.md |
| GRD-IO-005 | Workbook templates (.xltx) | Grid | V1 | GRD-IO-002, SHL-LCH-007 | 10_grid/18_file-io.md |
| GRD-IO-006 | Open CSV files | Grid | MVP | GRD-CEL-003, XCT-LOC-001 | 10_grid/18_file-io.md |
| GRD-IO-007 | Text Import Wizard | Grid | V1 | GRD-IO-006 | 10_grid/18_file-io.md |
| GRD-IO-008 | Save as CSV and text | Grid | MVP | GRD-IO-006 | 10_grid/18_file-io.md |
| GRD-IO-009 | Open and save OpenDocument spreadsheets (.ods) | Grid | V1 | GRD-IO-010 | 10_grid/18_file-io.md |
| GRD-IO-010 | Formula translation between OOXML and OpenFormula | Grid | V1 | GRD-FX-001 | 10_grid/18_file-io.md |
| GRD-IO-011 | Legacy and other spreadsheet formats | Grid | V2 | GRD-IO-002 | 10_grid/18_file-io.md |
| GRD-IO-012 | Encrypted workbooks (password to open) | Grid | V1 | GRD-IO-002 | 10_grid/18_file-io.md |
| GRD-IO-013 | Password to modify and read-only recommended | Grid | V2 | GRD-IO-002 | 10_grid/18_file-io.md |
| GRD-IO-014 | Compatibility and feature-loss warnings | Grid | V1 | GRD-IO-009 | 10_grid/18_file-io.md |
| GRD-IO-015 | Open and repair | Grid | V2 | GRD-IO-001 | 10_grid/18_file-io.md |
| GRD-IO-016 | Document properties | Grid | MVP | SHL-SET-002 | 10_grid/18_file-io.md |
| GRD-PGS-001 | Page setup: orientation, paper, margins, centering | Grid | MVP | XCT-PRN-001 | 10_grid/18_file-io.md |
| GRD-PGS-002 | Print area | Grid | MVP | GRD-FX-014 | 10_grid/18_file-io.md |
| GRD-PGS-003 | Print titles | Grid | V1 | GRD-PGS-001 | 10_grid/18_file-io.md |
| GRD-PGS-004 | Scaling to fit | Grid | MVP | GRD-PGS-001 | 10_grid/18_file-io.md |
| GRD-PGS-005 | Headers and footers | Grid | V1 | GRD-PGS-001 | 10_grid/18_file-io.md |
| GRD-PGS-006 | Page breaks and Page Break Preview | Grid | V1 | GRD-PGS-001 | 10_grid/18_file-io.md |
| GRD-PGS-007 | Page Layout view | Grid | V2 | GRD-PGS-005 | 10_grid/18_file-io.md |
| GRD-PGS-008 | Sheet print options | Grid | V1 | GRD-PGS-001 | 10_grid/18_file-io.md |
| GRD-PGS-009 | Print and export scope for workbooks | Grid | MVP | XCT-PRN-001, GRD-PGS-001 | 10_grid/18_file-io.md |
| PAG-UI-001 | Main window | Page | MVP | SHL-WIN-001, XCT-ACC-001 | 20_page/200_ui-layout.md |
| PAG-UI-002 | Ribbon | Page | MVP | PAG-UI-001 | 20_page/200_ui-layout.md |
| PAG-UI-003 | Print Layout view | Page | MVP | PAG-UI-001 | 20_page/200_ui-layout.md |
| PAG-UI-004 | Draft and Outline views | Page | V1 | PAG-PAR-010, PAG-STY-003 | 20_page/200_ui-layout.md |
| PAG-UI-005 | Read Mode, Web Layout and Focus | Page | V2 | PAG-UI-003 | 20_page/200_ui-layout.md |
| PAG-UI-006 | Navigation pane | Page | MVP | PAG-STY-003, PAG-TXT-005 | 20_page/200_ui-layout.md |
| PAG-UI-007 | Rulers | Page | V1 | PAG-PAR-002, PAG-PAR-006 | 20_page/200_ui-layout.md |
| PAG-UI-008 | Status bar | Page | MVP | PAG-UI-001 | 20_page/200_ui-layout.md |
| PAG-UI-009 | Zoom | Page | MVP | XCT-ACC-004 | 20_page/200_ui-layout.md |
| PAG-UI-010 | Window commands | Page | V2 | SHL-WIN-002 | 20_page/200_ui-layout.md |
| PAG-UI-011 | Mini toolbar and context menus | Page | V1 | PAG-UI-001 | 20_page/200_ui-layout.md |
| PAG-UI-012 | Paragraph dialog layout | Page | MVP | PAG-PAR-009 | 20_page/200_ui-layout.md |
| PAG-UI-013 | Styles pane layout | Page | MVP | PAG-STY-009 | 20_page/200_ui-layout.md |
| PAG-PAR-001 | Alignment | Page | MVP | PAG-TXT-001 | 20_page/201_text-and-paragraph.md |
| PAG-PAR-002 | Indents | Page | MVP | PAG-PAR-001 | 20_page/201_text-and-paragraph.md |
| PAG-PAR-003 | Spacing before and after paragraphs | Page | MVP | PAG-PAR-001 | 20_page/201_text-and-paragraph.md |
| PAG-PAR-004 | Line spacing | Page | MVP | PAG-PAR-001 | 20_page/201_text-and-paragraph.md |
| PAG-PAR-005 | Pagination controls | Page | MVP | PAG-PAR-001 | 20_page/201_text-and-paragraph.md |
| PAG-PAR-006 | Tab stops and leaders | Page | MVP | PAG-PAR-002 | 20_page/201_text-and-paragraph.md |
| PAG-PAR-007 | Paragraph borders and shading | Page | V1 | PAG-PAR-001, XCT-SPL-002 | 20_page/201_text-and-paragraph.md |
| PAG-PAR-008 | Drop cap | Page | V2 | PAG-PAR-001 | 20_page/201_text-and-paragraph.md |
| PAG-PAR-009 | Paragraph dialog | Page | MVP | PAG-PAR-001, PAG-PAR-002, PAG-PAR-003, PAG-PAR-004 | 20_page/201_text-and-paragraph.md |
| PAG-PAR-010 | Outline level and collapsible headings | Page | V1 | PAG-PAR-009 | 20_page/201_text-and-paragraph.md |
| PAG-PAR-011 | Hyphenation | Page | V2 | PAG-PAR-005, PAG-TXT-006 | 20_page/201_text-and-paragraph.md |
| PAG-PAR-012 | Paragraph direction | Page | V1 | XCT-LOC-006, PAG-PAR-001 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-001 | Typing and the paragraph model | Page | MVP | XCT-UND-001 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-002 | Cursor movement and selection | Page | MVP | PAG-TXT-001, XCT-ACC-001 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-003 | Show/hide formatting marks | Page | MVP | PAG-TXT-001 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-004 | Symbols and special characters | Page | V1 | PAG-TXT-001, XCT-FNT-001 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-005 | Find, replace and Navigation pane search | Page | MVP | XCT-FND-001 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-006 | Language of text | Page | V1 | XCT-SPL-001 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-007 | Font face and size | Page | MVP | XCT-FNT-001, XCT-FNT-002 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-008 | Bold, italic and underline | Page | MVP | PAG-TXT-001 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-009 | Strikethrough, superscript and subscript | Page | MVP | PAG-TXT-008 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-010 | Font color, highlight and character shading | Page | MVP | PAG-TXT-008 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-011 | Capitalization effects and hidden text | Page | V1 | PAG-TXT-008 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-012 | Character spacing, scale, position and kerning | Page | V2 | PAG-TXT-007 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-013 | Change Case | Page | V1 | PAG-TXT-001 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-014 | Font dialog | Page | MVP | PAG-TXT-007, PAG-TXT-008, PAG-TXT-009 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-015 | Text effects | Page | V2 | PAG-TXT-014 | 20_page/201_text-and-paragraph.md |
| PAG-TXT-016 | Copy formatting and clear formatting | Page | MVP | PAG-TXT-014, PAG-PAR-009 | 20_page/201_text-and-paragraph.md |
| PAG-STY-001 | Style model and inheritance | Page | MVP | PAG-TXT-014, PAG-PAR-009 | 20_page/202_styles.md |
| PAG-STY-002 | Document defaults | Page | MVP | PAG-STY-001 | 20_page/202_styles.md |
| PAG-STY-003 | Built-in styles | Page | MVP | PAG-STY-001 | 20_page/202_styles.md |
| PAG-STY-004 | Apply styles | Page | MVP | PAG-STY-001 | 20_page/202_styles.md |
| PAG-STY-005 | Styles gallery | Page | MVP | PAG-STY-004 | 20_page/202_styles.md |
| PAG-STY-006 | Modify Style dialog | Page | MVP | PAG-STY-001 | 20_page/202_styles.md |
| PAG-STY-007 | Update style to match selection | Page | V1 | PAG-STY-006 | 20_page/202_styles.md |
| PAG-STY-008 | Create a style from formatting | Page | V1 | PAG-STY-006 | 20_page/202_styles.md |
| PAG-STY-009 | Styles pane | Page | MVP | PAG-STY-004, PAG-UI-001 | 20_page/202_styles.md |
| PAG-STY-010 | Manage Styles and Organizer | Page | V2 | PAG-STY-009 | 20_page/202_styles.md |
| PAG-STY-011 | Style Inspector and Reveal Formatting | Page | V2 | PAG-STY-009 | 20_page/202_styles.md |
| PAG-STY-012 | Document themes in Page | Page | V1 | GRD-FMT-017, PAG-STY-001 | 20_page/202_styles.md |
| PAG-STY-013 | Normal template and attached templates | Page | V1 | SHL-PRT-001, SHL-LCH-007 | 20_page/202_styles.md |
| PAG-STY-014 | Style sets and paragraph spacing presets | Page | V2 | PAG-STY-006, PAG-STY-012 | 20_page/202_styles.md |
| PAG-LAY-001 | Section breaks | Page | MVP | PAG-TXT-001 | 20_page/203_page-layout-sections.md |
| PAG-LAY-002 | Page and column breaks | Page | MVP | PAG-TXT-001 | 20_page/203_page-layout-sections.md |
| PAG-LAY-003 | Margins and gutter | Page | MVP | PAG-LAY-001 | 20_page/203_page-layout-sections.md |
| PAG-LAY-004 | Multiple-page setups: mirror margins, 2 pages per sheet, book fold | Page | V1 | PAG-LAY-003, XCT-PRN-001 | 20_page/203_page-layout-sections.md |
| PAG-LAY-005 | Orientation | Page | MVP | PAG-LAY-001 | 20_page/203_page-layout-sections.md |
| PAG-LAY-006 | Paper size | Page | MVP | PAG-LAY-001 | 20_page/203_page-layout-sections.md |
| PAG-LAY-007 | Vertical alignment of text on the page | Page | V1 | PAG-LAY-008 | 20_page/203_page-layout-sections.md |
| PAG-LAY-008 | Page Setup dialog | Page | MVP | PAG-LAY-003, PAG-LAY-005, PAG-LAY-006 | 20_page/203_page-layout-sections.md |
| PAG-LAY-009 | Text columns | Page | V1 | PAG-LAY-001 | 20_page/203_page-layout-sections.md |
| PAG-LAY-010 | Headers and footers | Page | MVP | PAG-LAY-001, PAG-TXT-001 | 20_page/203_page-layout-sections.md |
| PAG-LAY-011 | Page numbers | Page | MVP | PAG-LAY-010 | 20_page/203_page-layout-sections.md |
| PAG-LAY-012 | Line numbers | Page | V2 | PAG-LAY-008 | 20_page/203_page-layout-sections.md |
| PAG-LAY-013 | Page borders | Page | V1 | PAG-LAY-001, PAG-PAR-007 | 20_page/203_page-layout-sections.md |
| PAG-LAY-014 | Page color and background | Page | V2 | PAG-LAY-008 | 20_page/203_page-layout-sections.md |
| PAG-LAY-015 | Watermarks | Page | V1 | PAG-LAY-010, PAG-IMG-001 | 20_page/203_page-layout-sections.md |
| PAG-TBL-001 | Insert a table | Page | MVP | PAG-TXT-001 | 20_page/204_tables.md |
| PAG-TBL-002 | Move around and select in tables | Page | MVP | PAG-TBL-001, PAG-TXT-002 | 20_page/204_tables.md |
| PAG-TBL-003 | Insert and delete rows, columns and cells | Page | MVP | PAG-TBL-001 | 20_page/204_tables.md |
| PAG-TBL-004 | Merge and split cells; split table | Page | MVP | PAG-TBL-003 | 20_page/204_tables.md |
| PAG-TBL-005 | Column width, row height and AutoFit | Page | MVP | PAG-TBL-001 | 20_page/204_tables.md |
| PAG-TBL-006 | Table Properties dialog | Page | MVP | PAG-TBL-005 | 20_page/204_tables.md |
| PAG-TBL-007 | Header rows and rows across pages | Page | MVP | PAG-TBL-006, PAG-LAY-001 | 20_page/204_tables.md |
| PAG-TBL-008 | Table styles and style options | Page | V1 | PAG-STY-001, PAG-TBL-001 | 20_page/204_tables.md |
| PAG-TBL-009 | Borders and shading for tables and cells | Page | MVP | PAG-TBL-001 | 20_page/204_tables.md |
| PAG-TBL-010 | Convert text to table and table to text | Page | V1 | PAG-TBL-001 | 20_page/204_tables.md |
| PAG-TBL-011 | Sort table rows | Page | V1 | PAG-TBL-001, XCT-LOC-001 | 20_page/204_tables.md |
| PAG-TBL-012 | Formulas in table cells | Page | V2 | PAG-TBL-001 | 20_page/204_tables.md |
| PAG-TBL-013 | Floating tables (text wrapping) | Page | V1 | PAG-TBL-006 | 20_page/204_tables.md |
| PAG-TBL-014 | Nested tables and cell text direction | Page | V1 | PAG-TBL-001 | 20_page/204_tables.md |
| PAG-IMG-001 | Insert pictures from the device | Page | MVP | PAG-TXT-001, XCT-CLP-006 | 20_page/205_images-shapes.md |
| PAG-IMG-002 | Online pictures, stock images, icons and 3-D models | Page | OUT | PAG-IMG-001 | 20_page/205_images-shapes.md |
| PAG-IMG-003 | Layout options: text wrapping | Page | MVP | PAG-IMG-001 | 20_page/205_images-shapes.md |
| PAG-IMG-004 | Position, size and anchors (Layout dialog) | Page | V1 | PAG-IMG-003 | 20_page/205_images-shapes.md |
| PAG-IMG-005 | Resize, rotate and flip | Page | MVP | PAG-IMG-001 | 20_page/205_images-shapes.md |
| PAG-IMG-006 | Crop pictures | Page | V1 | PAG-IMG-005 | 20_page/205_images-shapes.md |
| PAG-IMG-007 | Picture corrections and color | Page | V2 | PAG-IMG-001 | 20_page/205_images-shapes.md |
| PAG-IMG-008 | Compress pictures | Page | V2 | PAG-IMG-006 | 20_page/205_images-shapes.md |
| PAG-IMG-009 | Artistic effects and background removal | Page | OUT | PAG-IMG-007 | 20_page/205_images-shapes.md |
| PAG-IMG-010 | Picture styles and effects | Page | V2 | PAG-IMG-001 | 20_page/205_images-shapes.md |
| PAG-IMG-011 | Alternative text | Page | V1 | XCT-ACC-005, PAG-IMG-001 | 20_page/205_images-shapes.md |
| PAG-IMG-012 | Shapes | Page | V1 | PAG-IMG-003 | 20_page/205_images-shapes.md |
| PAG-IMG-013 | Shape formatting and styles | Page | V1 | PAG-IMG-012 | 20_page/205_images-shapes.md |
| PAG-IMG-014 | Text boxes | Page | V1 | PAG-IMG-012 | 20_page/205_images-shapes.md |
| PAG-IMG-015 | Group, align, order and the Selection pane | Page | V1 | PAG-IMG-003 | 20_page/205_images-shapes.md |
| PAG-IMG-016 | WordArt | Page | V2 | PAG-IMG-014, PAG-TXT-015 | 20_page/205_images-shapes.md |
| PAG-IMG-017 | SmartArt graphics | Page | OUT | PAG-IO-001 | 20_page/205_images-shapes.md |
| PAG-IMG-018 | Drawing canvas and ink | Page | V2 | PAG-IMG-012 | 20_page/205_images-shapes.md |
| PAG-IMG-019 | Charts in Page documents | Page | V1 | GRD-CHT-001, PAG-IMG-003 | 20_page/205_images-shapes.md |
| PAG-LST-001 | Create bulleted and numbered lists | Page | MVP | PAG-PAR-002 | 20_page/206_lists.md |
| PAG-LST-002 | Automatic lists while typing | Page | V1 | PAG-LST-001, XCT-SPL-002 | 20_page/206_lists.md |
| PAG-LST-003 | Restart, continue and set numbering value | Page | MVP | PAG-LST-001 | 20_page/206_lists.md |
| PAG-LST-004 | Define new bullet | Page | V1 | PAG-LST-001, PAG-TXT-004 | 20_page/206_lists.md |
| PAG-LST-005 | Define new number format | Page | V1 | PAG-LST-001 | 20_page/206_lists.md |
| PAG-LST-006 | Multilevel lists | Page | V1 | PAG-LST-005 | 20_page/206_lists.md |
| PAG-LST-007 | List styles and heading numbering | Page | V1 | PAG-LST-006, PAG-STY-001 | 20_page/206_lists.md |
| PAG-LST-008 | List indents and number formatting | Page | MVP | PAG-LST-001, PAG-PAR-002 | 20_page/206_lists.md |
| PAG-LST-009 | Numbering in tables and LISTNUM fields | Page | V2 | PAG-LST-006, PAG-TBL-001 | 20_page/206_lists.md |
| PAG-REF-001 | Field model and field commands | Page | MVP | PAG-TXT-001 | 20_page/207_references.md |
| PAG-REF-002 | Table of contents | Page | MVP | PAG-REF-001, PAG-STY-003 | 20_page/207_references.md |
| PAG-REF-003 | Mark table of contents entries | Page | V2 | PAG-REF-002 | 20_page/207_references.md |
| PAG-REF-004 | Footnotes and endnotes | Page | MVP | PAG-LAY-001, PAG-TXT-001 | 20_page/207_references.md |
| PAG-REF-005 | Captions | Page | V1 | PAG-REF-001, PAG-LST-007 | 20_page/207_references.md |
| PAG-REF-006 | Table of figures | Page | V1 | PAG-REF-005, PAG-REF-002 | 20_page/207_references.md |
| PAG-REF-007 | Cross-references | Page | V1 | PAG-REF-008, PAG-REF-001 | 20_page/207_references.md |
| PAG-REF-008 | Bookmarks | Page | V1 | PAG-TXT-001 | 20_page/207_references.md |
| PAG-REF-009 | Hyperlinks | Page | MVP | PAG-TXT-001, XCT-CLP-002 | 20_page/207_references.md |
| PAG-REF-010 | Citations and bibliography | Page | V2 | PAG-REF-001, SHL-PRT-001 | 20_page/207_references.md |
| PAG-REF-011 | Index | Page | V2 | PAG-REF-001 | 20_page/207_references.md |
| PAG-REF-012 | Table of authorities | Page | V2 | PAG-REF-011 | 20_page/207_references.md |
| PAG-REF-013 | Equation display | Page | V1 | XCT-FNT-003, PAG-TXT-001 | 20_page/207_references.md |
| PAG-REF-014 | Equation editor | Page | V2 | PAG-REF-013 | 20_page/207_references.md |
| PAG-REF-015 | Content controls and legacy form fields | Page | V1 | PAG-REF-001 | 20_page/207_references.md |
| PAG-REF-016 | Mail merge | Page | V2 | PAG-REF-001, GRD-IO-001 | 20_page/207_references.md |
| PAG-REV-001 | Comments | Page | MVP | SHL-SET-002, PAG-TXT-001 | 20_page/208_review.md |
| PAG-REV-002 | Track Changes | Page | MVP | PAG-REV-001 | 20_page/208_review.md |
| PAG-REV-003 | Markup views and display options | Page | MVP | PAG-REV-002 | 20_page/208_review.md |
| PAG-REV-004 | Accept and reject changes | Page | MVP | PAG-REV-002 | 20_page/208_review.md |
| PAG-REV-005 | Lock tracking | Page | V1 | PAG-REV-002, PAG-REV-008 | 20_page/208_review.md |
| PAG-REV-006 | Compare documents (legal blackline) | Page | V2 | PAG-REV-002 | 20_page/208_review.md |
| PAG-REV-007 | Combine revisions from several reviewers | Page | V2 | PAG-REV-006 | 20_page/208_review.md |
| PAG-REV-008 | Restrict editing | Page | V1 | PAG-REV-002, PAG-REF-015 | 20_page/208_review.md |
| PAG-REV-009 | Mark as Final and read-only recommendation | Page | V2 | PAG-IO-001 | 20_page/208_review.md |
| PAG-REV-010 | Spelling, grammar and the Editor pane | Page | V1 | XCT-SPL-001, PAG-TXT-006 | 20_page/208_review.md |
| PAG-REV-011 | Word count | Page | MVP | PAG-UI-001 | 20_page/208_review.md |
| PAG-REV-012 | Document Inspector | Page | V2 | PAG-REV-001, PAG-REV-002, GRD-IO-016 | 20_page/208_review.md |
| PAG-REV-013 | Co-authoring, sharing and cloud review | Page | OUT | PAG-REV-001 | 20_page/208_review.md |
| PAG-KEY-001 | Shortcut model and platform mapping | Page | MVP | GRD-KEY-001 | 20_page/209_shortcuts.md |
| PAG-KEY-002 | File, window and view | Page | MVP | PAG-KEY-001, PAG-IO-002, PAG-UI-003 | 20_page/209_shortcuts.md |
| PAG-KEY-003 | Moving the insertion point | Page | MVP | PAG-TXT-002 | 20_page/209_shortcuts.md |
| PAG-KEY-004 | Selecting | Page | MVP | PAG-TXT-002 | 20_page/209_shortcuts.md |
| PAG-KEY-005 | Editing and clipboard | Page | MVP | XCT-UND-001, XCT-CLP-001 | 20_page/209_shortcuts.md |
| PAG-KEY-006 | Character formatting | Page | MVP | PAG-TXT-008, PAG-TXT-014 | 20_page/209_shortcuts.md |
| PAG-KEY-007 | Paragraph formatting and styles | Page | MVP | PAG-PAR-001, PAG-STY-004 | 20_page/209_shortcuts.md |
| PAG-KEY-008 | Breaks and special characters | Page | MVP | PAG-TXT-001, PAG-LAY-002 | 20_page/209_shortcuts.md |
| PAG-KEY-009 | Tables | Page | MVP | PAG-TBL-002 | 20_page/209_shortcuts.md |
| PAG-KEY-010 | Fields, references and notes | Page | MVP | PAG-REF-001 | 20_page/209_shortcuts.md |
| PAG-KEY-011 | Review and proofing | Page | MVP | PAG-REV-001, PAG-REV-002 | 20_page/209_shortcuts.md |
| PAG-KEY-012 | Outline view | Page | V1 | PAG-UI-004 | 20_page/209_shortcuts.md |
| PAG-KEY-013 | Shortcuts for excluded or unspecified features | Page | OUT | PAG-KEY-001 | 20_page/209_shortcuts.md |
| PAG-IO-001 | Open .docx documents | Page | MVP | SHL-LCH-003, PAG-TXT-001 | 20_page/210_file-io.md |
| PAG-IO-002 | Save .docx documents | Page | MVP | PAG-IO-001, XCT-ASV-005 | 20_page/210_file-io.md |
| PAG-IO-003 | Preservation of unsupported content | Page | MVP | PAG-IO-001, GRD-IO-003 | 20_page/210_file-io.md |
| PAG-IO-004 | Compatibility mode | Page | V1 | PAG-IO-001 | 20_page/210_file-io.md |
| PAG-IO-005 | Macro-enabled documents (.docm, .dotm) | Page | MVP | PAG-IO-003 | 20_page/210_file-io.md |
| PAG-IO-006 | Templates (.dotx) | Page | V1 | PAG-IO-002, SHL-LCH-007 | 20_page/210_file-io.md |
| PAG-IO-007 | OpenDocument Text (.odt) | Page | V1 | PAG-IO-001, PAG-IO-014 | 20_page/210_file-io.md |
| PAG-IO-008 | Rich Text Format (.rtf) | Page | V1 | PAG-IO-001 | 20_page/210_file-io.md |
| PAG-IO-009 | Plain text (.txt) and encodings | Page | MVP | PAG-IO-001, XCT-LOC-001 | 20_page/210_file-io.md |
| PAG-IO-010 | Legacy Word binary documents (.doc, .dot) | Page | V2 | PAG-IO-002 | 20_page/210_file-io.md |
| PAG-IO-011 | Other formats (web page, XML, older word-processor formats) | Page | OUT | PAG-IO-002 | 20_page/210_file-io.md |
| PAG-IO-012 | Export to PDF (Page specifics) | Page | MVP | XCT-PDF-001, PAG-LAY-001 | 20_page/210_file-io.md |
| PAG-IO-013 | Open and repair; recover text | Page | V2 | PAG-IO-001 | 20_page/210_file-io.md |
| PAG-IO-014 | Compatibility checker and feature-loss warnings | Page | V1 | PAG-IO-002 | 20_page/210_file-io.md |
| PAG-IO-015 | Password protection of documents | Page | V1 | GRD-IO-012, PAG-IO-002 | 20_page/210_file-io.md |
| PAG-IO-016 | Document properties | Page | MVP | GRD-IO-016 | 20_page/210_file-io.md |
| DCK-UI-001 | Main window (Normal view) | Deck | MVP | SHL-WIN-001, XCT-ACC-001 | 30_deck/300_ui-layout.md |
| DCK-UI-002 | Ribbon | Deck | MVP | DCK-UI-001 | 30_deck/300_ui-layout.md |
| DCK-UI-003 | Slide Sorter view | Deck | MVP | DCK-SLD-003, DCK-UI-001 | 30_deck/300_ui-layout.md |
| DCK-UI-004 | Outline view | Deck | V1 | DCK-OBJ-001, DCK-SLD-002 | 30_deck/300_ui-layout.md |
| DCK-UI-005 | Notes Page, Reading View and master views | Deck | V1 | DCK-MST-010, DCK-SHW-001 | 30_deck/300_ui-layout.md |
| DCK-UI-006 | Status bar | Deck | MVP | DCK-UI-001 | 30_deck/300_ui-layout.md |
| DCK-UI-007 | Zoom | Deck | MVP | XCT-ACC-004 | 30_deck/300_ui-layout.md |
| DCK-UI-008 | Presenter View screen | Deck | MVP | DCK-SHW-003 | 30_deck/300_ui-layout.md |
| DCK-UI-009 | Panes: Format, Animation, Selection, Comments | Deck | MVP | DCK-UI-001 | 30_deck/300_ui-layout.md |
| DCK-UI-010 | Comments in Deck | Deck | V1 | PAG-REV-001, DCK-UI-009 | 30_deck/300_ui-layout.md |
| DCK-SLD-001 | Presentation and slide model | Deck | MVP | DCK-MST-001 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-002 | Add, duplicate and delete slides | Deck | MVP | DCK-SLD-001, DCK-SLD-004 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-003 | Reorder, copy and paste slides | Deck | MVP | DCK-SLD-001, XCT-CLP-001 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-004 | Slide layouts and placeholders | Deck | MVP | DCK-MST-001 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-005 | Apply and reset a layout | Deck | MVP | DCK-SLD-004 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-006 | AutoFit and overflowing text | Deck | V1 | DCK-OBJ-001 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-007 | Sections | Deck | V1 | DCK-SLD-003 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-008 | Hide a slide | Deck | V1 | DCK-SLD-001 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-009 | Slide size | Deck | MVP | DCK-SLD-001 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-010 | Slide numbers, date and footer | Deck | MVP | DCK-SLD-004 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-011 | Slide background | Deck | V1 | DCK-MST-001 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-012 | Speaker notes | Deck | MVP | DCK-SLD-001 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-013 | Reuse slides from another presentation | Deck | V1 | DCK-SLD-003, DCK-IO-001 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-014 | Slide titles for accessibility | Deck | V1 | DCK-SLD-004, XCT-ACC-006 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-015 | Zoom links (summary, section and slide zoom) | Deck | V2 | DCK-SLD-007, DCK-SHW-001 | 30_deck/301_slides-and-layouts.md |
| DCK-SLD-016 | Designer and AI-generated slides | Deck | OUT | DCK-SLD-004 | 30_deck/301_slides-and-layouts.md |
| DCK-MST-001 | Slide master model | Deck | MVP | GRD-FMT-017 | 30_deck/302_masters-themes.md |
| DCK-MST-002 | Slide Master view | Deck | V1 | DCK-MST-001, DCK-UI-001 | 30_deck/302_masters-themes.md |
| DCK-MST-003 | Multiple masters and preserving masters | Deck | V1 | DCK-MST-002 | 30_deck/302_masters-themes.md |
| DCK-MST-004 | Themes and variants | Deck | MVP | DCK-MST-001 | 30_deck/302_masters-themes.md |
| DCK-MST-005 | Theme colors | Deck | V1 | DCK-MST-004, SHL-PRT-001 | 30_deck/302_masters-themes.md |
| DCK-MST-006 | Theme fonts and default font | Deck | V1 | DCK-MST-004, XCT-FNT-001 | 30_deck/302_masters-themes.md |
| DCK-MST-007 | Theme effects and background styles | Deck | V2 | DCK-MST-004 | 30_deck/302_masters-themes.md |
| DCK-MST-008 | Save a theme | Deck | V2 | DCK-MST-004, SHL-PRT-001 | 30_deck/302_masters-themes.md |
| DCK-MST-009 | Templates (.potx) | Deck | V1 | DCK-IO-002, SHL-LCH-007 | 30_deck/302_masters-themes.md |
| DCK-MST-010 | Notes master and Notes Page view | Deck | V1 | DCK-SLD-012 | 30_deck/302_masters-themes.md |
| DCK-MST-011 | Handout master | Deck | V2 | DCK-MST-001, XCT-PRN-001 | 30_deck/302_masters-themes.md |
| DCK-MST-012 | Online themes and design suggestions | Deck | OUT | DCK-MST-004 | 30_deck/302_masters-themes.md |
| DCK-OBJ-001 | Text in placeholders and text boxes | Deck | MVP | DCK-SLD-004, PAG-TXT-007 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-002 | Paragraph alignment, spacing and indentation | Deck | MVP | DCK-OBJ-001 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-003 | Bullets and numbering on slides | Deck | MVP | DCK-OBJ-002 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-004 | Text box options: direction, margins, wrap, columns | Deck | V1 | DCK-OBJ-001 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-005 | Shapes, freeforms and edit points | Deck | MVP | DCK-SLD-001, DCK-OBJ-001 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-006 | Merge shapes | Deck | V2 | DCK-OBJ-005 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-007 | Shape and picture formatting | Deck | MVP | DCK-OBJ-005, DCK-MST-004 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-008 | Insert pictures | Deck | MVP | PAG-IMG-001 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-009 | Arrange: align, distribute, order, group, rotate | Deck | MVP | DCK-OBJ-005 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-010 | Gridlines, guides and Smart Guides | Deck | V1 | DCK-OBJ-009 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-011 | Alt text and reading order | Deck | V1 | PAG-IMG-011, XCT-ACC-006 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-012 | Insert video from file | Deck | V1 | DCK-OBJ-008, DCK-ANI-001 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-013 | Insert and record audio | Deck | V1 | DCK-OBJ-012 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-014 | Trim media and bookmarks | Deck | V2 | DCK-OBJ-012 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-015 | Compress media and pictures; embed fonts | Deck | V1 | PAG-IMG-008, XCT-FNT-004 | 30_deck/303_text-shapes-images.md |
| DCK-OBJ-016 | Online video, icons, stock media, screen recording, cameo | Deck | OUT | DCK-OBJ-008 | 30_deck/303_text-shapes-images.md |
| DCK-TBC-001 | Insert a table | Deck | MVP | DCK-OBJ-001 | 30_deck/304_tables-charts.md |
| DCK-TBC-002 | Edit table structure | Deck | MVP | DCK-TBC-001 | 30_deck/304_tables-charts.md |
| DCK-TBC-003 | Table styles and formatting | Deck | V1 | DCK-TBC-001, DCK-MST-005 | 30_deck/304_tables-charts.md |
| DCK-TBC-004 | Animate parts of a table | Deck | V2 | DCK-TBC-001, DCK-ANI-001 | 30_deck/304_tables-charts.md |
| DCK-TBC-005 | Insert a chart | Deck | MVP | GRD-CHT-001, GRD-CHT-024 | 30_deck/304_tables-charts.md |
| DCK-TBC-006 | Edit chart data | Deck | MVP | DCK-TBC-005, GRD-IO-001 | 30_deck/304_tables-charts.md |
| DCK-TBC-007 | Paste Grid tables and charts (link, embed, picture) | Deck | V1 | DCK-TBC-005, XCT-CLP-003 | 30_deck/304_tables-charts.md |
| DCK-TBC-008 | Animate charts by series or category | Deck | V2 | DCK-TBC-005, DCK-ANI-001 | 30_deck/304_tables-charts.md |
| DCK-TBC-009 | Embedded Grid worksheet object | Deck | V2 | DCK-TBC-007, GRD-IO-002 | 30_deck/304_tables-charts.md |
| DCK-TBC-010 | SmartArt on slides | Deck | OUT | PAG-IMG-017 | 30_deck/304_tables-charts.md |
| DCK-ANI-001 | Animation model and timeline | Deck | V1 | DCK-OBJ-001 | 30_deck/305_transitions-animations.md |
| DCK-ANI-002 | Apply, add and remove animation effects | Deck | V1 | DCK-ANI-001 | 30_deck/305_transitions-animations.md |
| DCK-ANI-003 | Animation Pane and timing | Deck | V1 | DCK-ANI-002 | 30_deck/305_transitions-animations.md |
| DCK-ANI-004 | Text animation by paragraph, word or letter | Deck | V1 | DCK-ANI-002 | 30_deck/305_transitions-animations.md |
| DCK-ANI-005 | Motion paths | Deck | V2 | DCK-ANI-002 | 30_deck/305_transitions-animations.md |
| DCK-ANI-006 | Effect options: sound, after animation, smoothing | Deck | V2 | DCK-ANI-003 | 30_deck/305_transitions-animations.md |
| DCK-ANI-007 | Triggers | Deck | V2 | DCK-ANI-003 | 30_deck/305_transitions-animations.md |
| DCK-ANI-008 | Slide transitions | Deck | MVP | DCK-SLD-001 | 30_deck/305_transitions-animations.md |
| DCK-ANI-009 | Transition timing, sound and auto-advance | Deck | V1 | DCK-ANI-008 | 30_deck/305_transitions-animations.md |
| DCK-ANI-010 | Morph transition | Deck | V2 | DCK-ANI-008 | 30_deck/305_transitions-animations.md |
| DCK-ANI-011 | Play animations off and reduced motion | Deck | V1 | DCK-ANI-001, XCT-ACC-003 | 30_deck/305_transitions-animations.md |
| DCK-SHW-001 | Start, navigate and end a slide show | Deck | MVP | DCK-SLD-001, DCK-ANI-008 | 30_deck/306_slideshow-presenter-view.md |
| DCK-SHW-002 | Set Up Slide Show | Deck | V1 | DCK-SHW-001 | 30_deck/306_slideshow-presenter-view.md |
| DCK-SHW-003 | Presenter View | Deck | MVP | DCK-SHW-001, DCK-SLD-012 | 30_deck/306_slideshow-presenter-view.md |
| DCK-SHW-004 | Blank screen | Deck | MVP | DCK-SHW-001 | 30_deck/306_slideshow-presenter-view.md |
| DCK-SHW-005 | Laser pointer, pen and ink annotations | Deck | V1 | DCK-SHW-001 | 30_deck/306_slideshow-presenter-view.md |
| DCK-SHW-006 | Zoom into slide during the show | Deck | V2 | DCK-SHW-003 | 30_deck/306_slideshow-presenter-view.md |
| DCK-SHW-007 | Media controls during the show | Deck | V1 | DCK-OBJ-012, DCK-OBJ-013 | 30_deck/306_slideshow-presenter-view.md |
| DCK-SHW-008 | Hyperlinks and action buttons during the show | Deck | V1 | DCK-SHW-001, PAG-REF-009 | 30_deck/306_slideshow-presenter-view.md |
| DCK-SHW-009 | Custom shows | Deck | V2 | DCK-SHW-002 | 30_deck/306_slideshow-presenter-view.md |
| DCK-SHW-010 | Rehearse timings and record narration | Deck | V2 | DCK-ANI-009, DCK-OBJ-013 | 30_deck/306_slideshow-presenter-view.md |
| DCK-SHW-011 | Online and AI presentation features | Deck | OUT | DCK-SHW-003 | 30_deck/306_slideshow-presenter-view.md |
| DCK-SHW-012 | PowerPoint Show files open straight into the show | Deck | V1 | DCK-IO-002, DCK-SHW-001 | 30_deck/306_slideshow-presenter-view.md |
| DCK-KEY-001 | Shortcut model and platform mapping | Deck | MVP | GRD-KEY-001 | 30_deck/307_shortcuts.md |
| DCK-KEY-002 | Presentation, file and view commands | Deck | MVP | DCK-KEY-001, DCK-IO-002 | 30_deck/307_shortcuts.md |
| DCK-KEY-003 | Slides | Deck | MVP | DCK-SLD-002, DCK-SLD-003 | 30_deck/307_shortcuts.md |
| DCK-KEY-004 | Objects | Deck | MVP | DCK-OBJ-009 | 30_deck/307_shortcuts.md |
| DCK-KEY-005 | Text editing and formatting | Deck | MVP | DCK-OBJ-001, DCK-OBJ-002 | 30_deck/307_shortcuts.md |
| DCK-KEY-006 | Tables | Deck | MVP | DCK-TBC-002 | 30_deck/307_shortcuts.md |
| DCK-KEY-007 | Animation and media while editing | Deck | V1 | DCK-ANI-002, DCK-OBJ-012 | 30_deck/307_shortcuts.md |
| DCK-KEY-008 | Starting and navigating the show | Deck | MVP | DCK-SHW-001 | 30_deck/307_shortcuts.md |
| DCK-KEY-009 | Pointer, ink and rehearsal keys during the show | Deck | V1 | DCK-SHW-005 | 30_deck/307_shortcuts.md |
| DCK-KEY-010 | Media keys during the show | Deck | V1 | DCK-SHW-007 | 30_deck/307_shortcuts.md |
| DCK-KEY-011 | Presenter View keys | Deck | MVP | DCK-SHW-003 | 30_deck/307_shortcuts.md |
| DCK-KEY-012 | Shortcuts for excluded features | Deck | OUT | DCK-KEY-001 | 30_deck/307_shortcuts.md |
| DCK-IO-001 | Open .pptx presentations | Deck | MVP | SHL-LCH-003, DCK-SLD-001 | 30_deck/308_file-io.md |
| DCK-IO-002 | Save .pptx presentations | Deck | MVP | DCK-IO-001, XCT-ASV-005 | 30_deck/308_file-io.md |
| DCK-IO-003 | Preservation of unsupported content | Deck | MVP | DCK-IO-001, GRD-IO-003 | 30_deck/308_file-io.md |
| DCK-IO-004 | Macro-enabled presentations and add-ins | Deck | MVP | DCK-IO-003 | 30_deck/308_file-io.md |
| DCK-IO-005 | OpenDocument Presentation (.odp) | Deck | V1 | DCK-IO-001, DCK-IO-010 | 30_deck/308_file-io.md |
| DCK-IO-006 | Legacy binary presentations (.ppt, .pps, .pot) | Deck | V2 | DCK-IO-002 | 30_deck/308_file-io.md |
| DCK-IO-007 | Export to PDF (Deck specifics) | Deck | MVP | XCT-PDF-001, DCK-SLD-001 | 30_deck/308_file-io.md |
| DCK-IO-008 | Export slides as images | Deck | V1 | DCK-SLD-001 | 30_deck/308_file-io.md |
| DCK-IO-009 | Printing slides, notes, handouts and outline | Deck | V1 | XCT-PRN-001, DCK-MST-010 | 30_deck/308_file-io.md |
| DCK-IO-010 | Compatibility checker and feature-loss warnings | Deck | V1 | DCK-IO-002 | 30_deck/308_file-io.md |
| DCK-IO-011 | Export as video, web page or outline | Deck | OUT | DCK-IO-002 | 30_deck/308_file-io.md |
| DCK-IO-012 | Password protection and document properties | Deck | V1 | PAG-IO-015, GRD-IO-016 | 30_deck/308_file-io.md |

## Sources
- https://ecma-international.org/publications-and-standards/standards/ecma-376/
