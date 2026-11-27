---
id: GRD-UI
title: Grid screen layout
app: grid
tiers_present: [MVP, V1, V2]
related_files: [kb/10_grid/17_shortcuts.md, kb/10_grid/12_formatting.md, kb/10_grid/13_formula-engine.md, kb/40_cross-cutting.md, kb/02_launcher-and-shell.md]
sources_count: 9
---

# Grid screen layout

This file describes the regions of the Grid window and the main dialogs. Wireframes are schematic and drawn from scratch; they show element placement only, not the reference's artwork. Items marked [MVP] are required in the first release; unmarked items follow the tier of the linked feature.

### GRD-UI-001 — Main window and grid view
- **User task:** See and navigate the sheet.
- **Behavior:** From top to bottom, the window holds the title bar with the Quick Access Toolbar, the ribbon (GRD-UI-002), the formula bar with the Name Box (GRD-UI-003), the grid with column letters and row numbers, scroll bars, the sheet tab bar (GRD-UI-004) and the status bar (GRD-UI-005). The grid scrolls with the scroll bars, wheel and keyboard; panes can be frozen or split (GRD-DAT-015/016).
- **UI location:** Whole window.
- **Inputs/outputs:** View state per sheet (top-left cell, active cell, selection, zoom), saved in the file.
- **Edge cases:** Very large sheets must scroll smoothly; only visible cells are drawn [Planner note].
- **OOXML mapping:** `sheetView` (`@topLeftCell`, `@zoomScale`, `@tabSelected`), `selection` (`@activeCell`, `@sqref`).
- **Tier:** MVP
- **Depends on:** SHL-WIN-001

#### Wireframe: Grid main window

```text
+--------------------------------------------------------------------------+
| [QAT: Save Undo Redo]        Book1.xlsx - Grid                [_][#][X] | [MVP]
+--------------------------------------------------------------------------+
| File | Home | Insert | Page Layout | Formulas | Data | Review | View      | [MVP]
| [ ribbon groups for the selected tab ......................... ] [^]     |
+--------------------------------------------------------------------------+
| [Name Box A1 v] | x  v  fx | =SUM(B2:B9)                          [v]  | [MVP]
+----+--------+--------+--------+--------+--------+-----------------------+
|    |   A    |   B    |   C    |   D    |   E    |                     ^ | [MVP]
+----+--------+--------+--------+--------+--------+                     | |
|  1 |        |        |        |        |        |                     | |
|  2 |        |        |        |        |        |                     v |
+----+--------+--------+--------+--------+--------+-----------------------+
| < > | Sheet1 | Sheet2 | (+) |      [<========== horizontal scroll ==>]  | [MVP]
+--------------------------------------------------------------------------+
| Ready      Average: 4  Count: 8  Sum: 32   [Normal|Layout|Break] -[==]+ | [MVP]
+--------------------------------------------------------------------------+
```

### GRD-UI-002 — Ribbon
- **User task:** Find commands grouped by task.
- **Behavior:** Tabs File (backstage), Home, Insert, Page Layout, Formulas, Data, Review, View; contextual tabs appear for the selected object (Table Design, Chart Design, Format, Sparkline, PivotTable Analyze). Each tab holds named groups; groups with more options show a dialog launcher. The ribbon can be collapsed (Ctrl+F1). KeyTips (Alt then letters) reach every command (XCT-ACC-007).
- **UI location:** Top of window.
- **Inputs/outputs:** Command invocations.
- **Edge cases:** At narrow widths groups collapse into single buttons. Draw, Help and the Automate/Developer tabs are not offered. KeyTips ship with XCT-ACC-007 (V1).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-UI-001

#### Wireframe: Grid ribbon (Home tab)

```text
+--------------------------------------------------------------------------------+
| File | [Home] | Insert | Page Layout | Formulas | Data | Review | View          | [MVP]
+-----------+----------------------+---------------------+-----------+-----------+
| Paste  Cut| Font  v  11 v  A^ Av | =  =  =   Wrap      | General v | Cond.Fmt v| 
|       Copy| B I U  [bd] [fill]   | <  -  >   Merge v   | % , .0 .00| Fmt Table | 
| FmtPainter| [color]              | indent - +          |           | Cell Style| 
+-- Clipboard [>] -- Font [>] ------ Alignment [>] ------- Number [>] -- Styles --+
| Insert v  Delete v  Format v | Sum v  Fill v  Clear v  Sort&Filter v  Find v   |
+------------ Cells ------------------------------- Editing ----------------------+
  [MVP]: Clipboard, Font, Alignment, Number, Cells, Editing;
         Styles › Conditional Formatting (GRD-FMT-020), Format as Table (GRD-TBL-001)
  [V1]: Styles › Cell Styles (GRD-FMT-016)
  [>] = dialog launcher (opens Format Cells on the matching tab)
```

### GRD-UI-003 — Formula bar and Name Box
- **User task:** See and edit the active cell's content; jump to a cell or name.
- **Behavior:** The Name Box shows the active cell address or the selected named range; typing an address or name and pressing Enter selects it, typing a new name over a selection defines it (GRD-FX-014). The formula bar shows the cell's raw content (formula or constant), can be expanded to several lines (Ctrl+Shift+U), and has Cancel, Enter and Insert Function (fx) buttons while editing. The formula bar can be hidden from View › Show [UNVERIFIED location].
- **UI location:** Below the ribbon.
- **Inputs/outputs:** Cell content edits.
- **Edge cases:** Hidden formulas on protected sheets show an empty formula bar (GRD-FMT protection).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-UI-001, GRD-CEL-001

### GRD-UI-004 — Sheet tab bar
- **User task:** Switch, add and organize sheets.
- **Behavior:** Shows one tab per visible sheet with its name and optional color, navigation arrows, and a "+" button to insert a sheet. The tab context menu offers Insert, Delete, Rename, Move or Copy, Tab Color, Hide/Unhide and Protect Sheet (GRD-SHT-*). Ctrl+Page Up/Down moves between sheets.
- **UI location:** Bottom-left, sharing a row with the horizontal scroll bar (the divider can be dragged).
- **Inputs/outputs:** Active sheet.
- **Edge cases:** Hidden sheets have no tab.
- **OOXML mapping:** `workbookView/@activeTab`, `@firstSheet`, `@tabRatio`.
- **Tier:** MVP
- **Depends on:** GRD-SHT-001

### GRD-UI-005 — Status bar
- **User task:** See mode indicators and quick totals for the selection.
- **Behavior:** Left: cell mode (Ready, Enter, Edit, Point) and indicators (Caps Lock, Num Lock, Scroll Lock, Fixed Decimal, Overtype, End Mode, Extend/Add selection mode, page number in Page Layout view). Right: aggregates of the selection — Average, Count and Sum on by default; Numerical Count, Minimum and Maximum off by default — then view buttons (Normal, Page Layout, Page Break Preview) and the zoom slider. Right-click customizes which items show.
- **UI location:** Bottom of window.
- **Inputs/outputs:** Display only (customization saved per user in settings).
- **Edge cases:** Signatures, permissions, upload status and macro-recording items are not offered (no cloud, no macros).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-UI-001

### GRD-UI-006 — Zoom
- **User task:** Make cells larger or smaller on screen.
- **Behavior:** Zoom slider with − and + buttons, Ctrl+wheel, View › Zoom (dialog with percentage), Zoom to Selection and 100%. The level is stored per sheet.
- **UI location:** Status bar; View › Zoom group.
- **Inputs/outputs:** Zoom percentage (10%–400%).
- **Edge cases:** Zoom does not affect printing.
- **OOXML mapping:** `sheetView/@zoomScale`, `@zoomScaleNormal`, `@zoomScalePageLayoutView`.
- **Tier:** MVP
- **Depends on:** XCT-ACC-004

### GRD-UI-007 — Show group on the View tab
- **User task:** Make the sheet look cleaner on screen.
- **Behavior:** View › Show groups the check boxes Gridlines, Headings and Formula Bar. Their behavior is defined in GRD-FMT-019 (gridlines and headings) and GRD-UI-003 (formula bar). Printing gridlines is separate (GRD-PGS-008).
- **UI location:** View › Show group.
- **Inputs/outputs:** Per-sheet view flags.
- **Edge cases:** none
- **OOXML mapping:** See GRD-FMT-019.
- **Tier:** MVP
- **Depends on:** GRD-FMT-019, GRD-UI-003

### GRD-UI-008 — Format Cells dialog layout
- **User task:** Set every formatting option for a selection in one place.
- **Behavior:** Layout of the dialog whose behavior is defined in GRD-FMT-014. Opened with Ctrl+1 or a dialog launcher. Six tabs: Number (category list with sample and options), Alignment, Font, Border, Fill, and Protection. OK applies to the selection; Cancel discards.
- **UI location:** Home › dialog launchers; context menu › Format Cells; Ctrl+1.
- **Inputs/outputs:** Cell format record.
- **Edge cases:** The reference article lists the fill tab under the older name "Patterns"; the label "Fill" is [UNVERIFIED] in that source.
- **OOXML mapping:** See GRD-FMT-014.
- **Tier:** MVP
- **Depends on:** GRD-FMT-014

#### Wireframe: Format Cells dialog

```text
+-------------------------- Format Cells --------------------------+
| [Number] | Alignment | Font | Border | Fill | Protection           | [MVP]
+------------------------------------------------------------------+
| Category:          | Sample: 1,234.50                             |
| > General          | Decimal places: [2 ^v]                       | [MVP]
|   Number           | [x] Use 1000 Separator (,)                   |
|   Currency         | Negative numbers:                            |
|   Accounting       |   -1,234.10                                  |
|   Date / Time      |   (1,234.10)                                 |
|   Percentage       |                                              |
|   Fraction / Sci.  |                                              |
|   Text / Special   |                                              |
|   Custom           | Type: [#,##0.00          ]  (Custom) [MVP]   |
+------------------------------------------------------------------+
|                                            [ OK ]  [ Cancel ]    |
+------------------------------------------------------------------+
  Tabs Alignment, Font, Border, Fill: [MVP]; Protection: [V1]
```

### GRD-UI-009 — Insert Function dialog layout
- **User task:** Find a function and fill in its arguments without memorizing syntax.
- **Behavior:** Layout of the dialogs whose behavior is defined in GRD-FX-044. Shift+F3 or the fx button opens it. "Search for a function" takes a description and Go lists likely matches; "Or select a category" lists Most Recently Used, All, or one category, alphabetically. Selecting a function shows its syntax and a short description; double-click (or OK) opens Function Arguments, showing one box per argument with its description, the value of each argument, the function result and the formula result. "Help on this function" opens the bundled local help topic (no online help).
- **UI location:** Formulas › Insert Function; fx button; Shift+F3.
- **Inputs/outputs:** Formula text inserted into the cell.
- **Edge cases:** Search runs over the bundled function descriptions offline [product decision].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-FX-044, GRD-UI-003

#### Wireframe: Insert Function dialog

```text
+------------------------- Insert Function --------------------------+
| Search for a function:                                             |
| [ add numbers                                       ]  [ Go ]      | [MVP]
| Or select a category: [ Most Recently Used        v ]              | [MVP]
| Select a function:                                                 |
| +----------------------------------------------------------------+ |
| | SUM                                                            | |
| | SUMIF                                                          | |
| | AVERAGE                                                        | |
| +----------------------------------------------------------------+ |
| SUM(number1,number2,...)                                           |
| Adds all the numbers in a range of cells.                          |
| Help on this function                         [ OK ] [ Cancel ]    |
+--------------------------------------------------------------------+
```

### GRD-UI-010 — Conditional Formatting Rules Manager layout
- **User task:** Review, order and edit all conditional formats.
- **Behavior:** Layout of the dialog whose behavior is defined in GRD-FMT-027. "Show formatting rules for" selects the current selection, a sheet, or a table. The list shows each rule, a format preview, its "Applies to" range and a Stop If True check box. Buttons: New Rule, Edit Rule, Delete Rule, Duplicate Rule, Move Up/Down. Rules are evaluated top to bottom; new rules go to the top; Stop If True cannot be set for data bars, color scales or icon sets.
- **UI location:** Home › Styles › Conditional Formatting › Manage Rules.
- **Inputs/outputs:** Rule list per sheet.
- **Edge cases:** Manual formats are not listed and lose to a true rule on the same property.
- **OOXML mapping:** See GRD-FMT-027.
- **Tier:** MVP
- **Depends on:** GRD-FMT-027

#### Wireframe: Conditional Formatting Rules Manager

```text
+---------------- Conditional Formatting Rules Manager ----------------+
| Show formatting rules for: [ Current Selection  v ]                  |
| [New Rule] [Edit Rule] [Delete Rule] [Duplicate Rule]  [^] [v]       |
+----------------------------+-----------+---------------+-------------+
| Rule (applied in order)    | Format    | Applies to    | Stop If True|
+----------------------------+-----------+---------------+-------------+
| Cell Value > 100           | [AaBbCc]  | =$B$2:$B$50   |    [x]      |
| Data Bar                   | [=====  ] | =$C$2:$C$50   |    [ ]      |
+----------------------------+-----------+---------------+-------------+
|                                  [ OK ]  [ Close ]  [ Apply ]        |
+----------------------------------------------------------------------+
  All controls [MVP] (follows GRD-FMT-027)
```

## Sources
- https://support.microsoft.com/en-us/accessibility/excel/keyboard-shortcuts-in-excel
- https://support.microsoft.com/en-us/excel/excel-status-bar-options
- https://support.microsoft.com/en-us/excel/insert-function-in-excel
- https://support.microsoft.com/en-us/excel/use-conditional-formatting-to-highlight-information-in-excel
- https://support.microsoft.com/en-us/office/show-or-hide-gridlines-on-a-worksheet-3ef5aacb-4539-4ad5-9945-5ed53772dc4d
- https://support.microsoft.com/en-us/office/zoom-in-or-out-of-a-document-presentation-or-worksheet-0a0ebbed-10e7-444b-b16b-6f0c090f8ec7
- https://support.microsoft.com/en-us/office/move-or-scroll-through-a-worksheet-06fc34b8-64bb-4d78-9b62-34656d700f82
- https://support.microsoft.com/en-us/help/922069/information-about-the-settings-in-the-format-cells-dialog-box-in-excel
- https://support.microsoft.com/en-us/excel/get-started/freeze-panes-to-lock-rows-and-columns
