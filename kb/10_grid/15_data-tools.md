---
id: GRD-DAT
title: Grid data tools (sort, filter, tables, validation, find, outline, pivot tables)
app: grid
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/10_grid/13_formula-engine.md, kb/10_grid/14_functions/math-trig-2.md, kb/10_grid/14_functions/lookup-reference.md, kb/10_grid/16_charts.md, kb/40_cross-cutting.md]
sources_count: 21
---

# Grid data tools

Most commands act on the "current region": the contiguous block of non-empty cells around the active cell. Grid detects whether the region has a header row (the first row's types differ from the rows below), and the user can override the detection.

## Sort and filter

### GRD-DAT-001 — Quick sort
- **User task:** Sort a list by one column in one click.
- **Behavior:** Sort A→Z or Z→A sorts the current region by the active cell's column, keeping each row together. Number columns sort smallest to largest; date columns sort oldest to newest.
- **UI location:** Data › Sort & Filter › Sort A to Z / Z to A; Home › Editing › Sort & Filter; filter drop-down; context menu › Sort.
- **Inputs/outputs:** Reordered rows (one undo step).
- **Edge cases:**
  - When only part of a region is selected, a dialog offers to expand the selection or to sort only the selection.
  - Ranges containing merged cells of unequal size are refused.
  - Formulas with relative references to other rows may give different results after sorting (reference behavior).
- **OOXML mapping:** Sorted values written to `sheetData`; `sortState` (inside `autoFilter` or `table`) records the last sort [UNVERIFIED that the reference writes it for plain ranges].
- **Tier:** MVP
- **Depends on:** GRD-DAT-003

### GRD-DAT-002 — Custom sort dialog
- **User task:** Sort by several columns, by color, or in a custom order.
- **Behavior:**
  - The dialog has levels; each level has Column, Sort On (Cell Values, Cell Color, Font Color, Conditional Formatting Icon) and Order (A→Z, Z→A, or a custom list from GRD-CEL-012; for colors, which color goes on top or bottom). Add, Delete, Copy and Move buttons manage the levels.
  - Options: "My data has headers", Case sensitive, and Orientation (top to bottom, or left to right).
  - Up to 64 levels in a single sort (reference limit).
- **UI location:** Data › Sort & Filter › Sort; Home › Sort & Filter › Custom Sort.
- **Inputs/outputs:** Sort specification.
- **Edge cases:** Left-to-right sorting is not available inside tables. Color sorting has no default order; the user picks it per level.
- **OOXML mapping:** `sortState/sortCondition` (`@ref`, `@descending`, `@sortBy`, `@customList`, `@dxfId`, `@iconSet`).
- **Tier:** V1
- **Depends on:** GRD-DAT-001

### GRD-DAT-003 — Sort order rules
- **User task:** Get predictable results when columns mix types.
- **Behavior:** In ascending order:
  - Numbers come first, from the most negative.
  - Text next, compared character by character without regard to case by default, so "A100" sorts after "A1" and before "A11".
  - Then logical values (FALSE before TRUE), then errors (all equal).
  - Blank cells always come last, in both ascending and descending sorts.
  - Descending order reverses everything except blanks.
- **UI location:** none (rule).
- **Inputs/outputs:** none
- **Edge cases:** Numbers stored as text sort as text. Leading spaces affect order. The text collation for non-ASCII characters follows the locale (XCT-LOC-001) [UNVERIFIED reference collation].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** none

### GRD-DAT-004 — AutoFilter
- **User task:** Show only the rows that match chosen values.
- **Behavior:** Turning filtering on adds a drop-down button to each header cell of the region. The drop-down offers sort commands, "Filter by Color", a type-specific filter submenu (GRD-DAT-005), a search box, and a checklist of distinct values with (Select All) and (Blanks). Rows that do not match are hidden (filtered-out rows, not manually hidden ones). Filtered columns show a filter icon on their button. The status bar shows "N of M records found" [UNVERIFIED wording].
- **UI location:** Data › Sort & Filter › Filter; Home › Sort & Filter › Filter; Ctrl+Shift+L.
- **Inputs/outputs:** Filter criteria per column.
- **Edge cases:** Only the first 10,000 unique values are listed in the checklist. One AutoFilter range per sheet, plus one per table. Date columns are grouped by year, month and day in the checklist.
- **OOXML mapping:** `sheetN.xml` › `autoFilter/@ref` › `filterColumn/filters/filter` (`@val`), `dateGroupItem`; hidden rows `row/@hidden`; defined name `_xlnm._FilterDatabase`.
- **Tier:** MVP
- **Depends on:** GRD-DAT-003

### GRD-DAT-005 — Number, text and custom filters
- **User task:** Filter by conditions rather than exact values.
- **Behavior:** Depending on the column's dominant type, the submenu shows Number Filters (equals, does not equal, greater/less than (or equal), between, Top 10, above/below average), Text Filters (equals, does not equal, begins with, ends with, contains, does not contain), or Date Filters (GRD-DAT-006). "Custom Filter" opens a two-condition dialog joined by And or Or; text conditions accept `?` and `*`.
- **UI location:** Filter drop-down › Number/Text Filters.
- **Inputs/outputs:** Criteria.
- **Edge cases:** For mixed-type columns the menu shown is for the most frequent type.
- **OOXML mapping:** `filterColumn/customFilters` (`@and`, `customFilter/@operator`, `@val`); `top10`; `dynamicFilter`.
- **Tier:** MVP
- **Depends on:** GRD-DAT-004

### GRD-DAT-006 — Date, color and top-N filters
- **User task:** Filter by relative dates, cell color or rank.
- **Behavior:**
  - Date Filters: before, after, between, tomorrow, today, yesterday, next/this/last week, month, quarter or year, year to date, and all dates in a period.
  - Filter by Color: cell color, font color or icon.
  - Top 10: items or percent, top or bottom.
  - Relative date filters are re-evaluated on Reapply.
- **UI location:** Filter drop-down.
- **Inputs/outputs:** Criteria.
- **Edge cases:** Relative date filters depend on the system date (volatile on Reapply).
- **OOXML mapping:** `dynamicFilter/@type` (for example `today`, `thisMonth`); `colorFilter` (`@dxfId`, `@cellColor`); `iconFilter`; `top10` (`@top`, `@percent`, `@val`).
- **Tier:** V1
- **Depends on:** GRD-DAT-005

### GRD-DAT-007 — Clear and reapply filters
- **User task:** Show all rows again, or refresh a filter after the data changed.
- **Behavior:** "Clear Filter From <column>" removes one column's criteria. Clear removes all criteria and keeps the drop-downs. Toggling Filter off removes the drop-downs and the criteria. Reapply re-evaluates the criteria after edits, formula changes or a new date.
- **UI location:** Data › Sort & Filter › Clear / Reapply; filter drop-down; Ctrl+Alt+L (reapply).
- **Inputs/outputs:** none
- **Edge cases:** Rows added below the range are not covered until the range is extended (tables extend automatically, GRD-TBL-001).
- **OOXML mapping:** As GRD-DAT-004.
- **Tier:** MVP
- **Depends on:** GRD-DAT-004

### GRD-DAT-008 — Advanced Filter
- **User task:** Filter with complex OR/AND criteria, or extract matching rows elsewhere.
- **Behavior:** A criteria range (header labels and condition rows: AND within a row, OR across rows; formulas allowed) is applied to a list range. The filter is applied in place, or the result is copied to another location. "Unique records only" removes duplicates from the result.
- **UI location:** Data › Sort & Filter › Advanced.
- **Inputs/outputs:** List range, criteria range, optional output range.
- **Edge cases:** Typing `=text` in a criteria cell must be entered as `="=text"` to mean exact match (reference quirk). The names `Criteria`, `Database` and `Extract` are set automatically.
- **OOXML mapping:** Defined names `_xlnm.Criteria`, `_xlnm._FilterDatabase`, `_xlnm.Extract`; hidden rows.
- **Tier:** V2
- **Depends on:** GRD-DAT-004

## Data cleanup

### GRD-DAT-009 — Remove Duplicates
- **User task:** Delete repeated rows.
- **Behavior:** The dialog lists the columns of the selection or table, with "My data has headers". Rows whose values are equal in all checked columns (the key) are duplicates; the first occurrence is kept and the others are deleted. A message reports how many were removed and how many unique values remain.
- **UI location:** Data › Data Tools › Remove Duplicates; Table Design › Tools › Remove Duplicates.
- **Inputs/outputs:** Deleted rows (one undo step).
- **Edge cases:** Comparison uses displayed values for formatted numbers [UNVERIFIED] and ignores case [UNVERIFIED]. Outlines and subtotals in the range are refused [UNVERIFIED].
- **OOXML mapping:** none (result rows written)
- **Tier:** V1
- **Depends on:** GRD-CEL-017

### GRD-DAT-010 — Text to Columns
- **User task:** Split one column into several (for example "Last, First").
- **Behavior:** A three-step wizard:
  1. Delimited or Fixed width.
  2. Delimiters (tab, semicolon, comma, space, other), "treat consecutive delimiters as one" and text qualifier — or, for fixed width, column breaks set in a preview (click to add, drag to move, double-click to remove).
  3. Per-column data format (General, Text, Date with order, Do not import) and destination.
  The result overwrites the cells to the right after a confirmation.
- **UI location:** Data › Data Tools › Text to Columns.
- **Inputs/outputs:** One column → several columns.
- **Edge cases:** Locale affects General parsing of numbers and dates (XCT-LOC-001). An "Advanced" option sets the decimal and thousands separators [UNVERIFIED].
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** GRD-CEL-003

## Data validation

### GRD-DAT-011 — Validation rules and drop-down lists
- **User task:** Restrict what can be typed, or offer a pick list.
- **Behavior:** Data Validation › Settings:
  - Allow: Any value, Whole number, Decimal, List, Date, Time, Text length or Custom.
  - Operators: between, not between, equal, not equal, greater, less, greater or equal, less or equal.
  - Limits can be constants, references or formulas. List sources are comma-separated items or a range; "In-cell dropdown" shows an arrow on the selected cell.
  - Custom takes a formula that must be TRUE.
  - "Ignore blank" lets empty cells pass.
  - Validation is checked when a value is typed. It does not apply to pasted values or to formula results.
- **UI location:** Data › Data Tools › Data Validation.
- **Inputs/outputs:** Rule per range.
- **Edge cases:** A list source on another sheet is allowed. The list separator in comma-separated items follows the locale (XCT-LOC-003). Pasting over validated cells replaces the validation unless Paste Special › Validation is used.
- **OOXML mapping:** `sheetN.xml` › `dataValidations/dataValidation` (`@type`, `@operator`, `@allowBlank`, `@showDropDown` — note that in the file this flag *hides* the arrow when true [UNVERIFIED], `@sqref`, `formula1`, `formula2`).
- **Tier:** MVP
- **Depends on:** GRD-FX-001

### GRD-DAT-012 — Input message and error alert
- **User task:** Guide users and react to invalid entries.
- **Behavior:**
  - Input Message tab: a title and message shown as a tooltip when the cell is selected.
  - Error Alert tab: style and text. Stop prevents the entry (Retry or Cancel). Warning asks for confirmation (Yes, No or Cancel). Information just informs (OK or Cancel).
  - Each part can be switched off.
- **UI location:** Data Validation dialog tabs.
- **Inputs/outputs:** Message texts.
- **Edge cases:** With the alert disabled, invalid entries are accepted silently.
- **OOXML mapping:** `dataValidation` (`@showInputMessage`, `@promptTitle`, `@prompt`, `@showErrorMessage`, `@errorStyle` stop|warning|information, `@errorTitle`, `@error`).
- **Tier:** V1
- **Depends on:** GRD-DAT-011

### GRD-DAT-013 — Circle invalid data
- **User task:** Find existing cells that break their validation rule.
- **Behavior:** "Circle Invalid Data" draws red ovals around violating cells. "Clear Validation Circles" removes them. The circles are not saved.
- **UI location:** Data › Data Validation › Circle Invalid Data.
- **Inputs/outputs:** Visual markers.
- **Edge cases:** The number of circles may be limited [UNVERIFIED].
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** GRD-DAT-011

## Find, view and structure

### GRD-DAT-014 — Grid find and replace
- **User task:** Locate or change content across a sheet or the whole workbook.
- **Behavior:** Extends XCT-FND-001.
  - Options: Within (Sheet or Workbook), Search by Rows or Columns, Look in (Formulas, Values, Notes, Comments on Find; Formulas only on Replace), Match case, Match entire cell contents, Format (find by format, or pick a format from a cell).
  - Find All lists every match (book, sheet, name, cell, value, formula) with a count; selecting an entry selects the cell.
  - Wildcards follow XCT-FND-002.
- **UI location:** Home › Editing › Find & Select › Find / Replace; Ctrl+F; Ctrl+H; Shift+F4 (find next).
- **Inputs/outputs:** Matches; replacements as one undo step.
- **Edge cases:** Replace cannot act on values computed by formulas, only on formula text. Protected cells are skipped with a message.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-FND-001

### GRD-DAT-015 — Freeze panes
- **User task:** Keep headers visible while scrolling.
- **Behavior:** Freeze Panes locks every row above the active cell and every column to its left. Freeze Top Row and Freeze First Column are shortcuts [UNVERIFIED that the Windows menu has both; documented for macOS]. Unfreeze Panes removes the freeze. Frozen panes do not scroll, and a thin line marks the boundary.
- **UI location:** View › Window › Freeze Panes.
- **Inputs/outputs:** Pane state (saved per sheet).
- **Edge cases:** Freezing and splitting cannot be active at the same time. Print titles are a separate feature (XCT-PRN-001).
- **OOXML mapping:** `sheetView/pane` (`@xSplit`, `@ySplit`, `@topLeftCell`, `@activePane`, `@state="frozen"`).
- **Tier:** MVP
- **Depends on:** GRD-UI-001

### GRD-DAT-016 — Split panes
- **User task:** View two or four distant areas of one sheet.
- **Behavior:** Split divides the window into two or four panes that scroll independently, at the active cell or by dragging the split bars. Clicking Split again removes the split.
- **UI location:** View › Window › Split.
- **Inputs/outputs:** Pane state.
- **Edge cases:** A reference limit of 4 panes per window.
- **OOXML mapping:** `sheetView/pane` with `@state="split"` and split sizes in twips [UNVERIFIED unit].
- **Tier:** V1
- **Depends on:** GRD-UI-001

### GRD-DAT-017 — Group and outline rows and columns
- **User task:** Collapse detail rows or columns under summary rows.
- **Behavior:** Group (Shift+Alt+Right [UNVERIFIED]) adds the selected rows or columns to the next outline level. Ungroup (Shift+Alt+Left [UNVERIFIED]) removes them. Outline symbols appear in the margin: level buttons 1…n, and +/− to show or hide detail. Auto Outline builds groups from formulas that summarize adjacent ranges. Settings choose whether summary rows are below and summary columns to the right. Up to 8 levels [UNVERIFIED].
- **UI location:** Data › Outline › Group / Ungroup / Show Detail / Hide Detail / Auto Outline / Clear Outline.
- **Inputs/outputs:** Outline levels per row and column.
- **Edge cases:** Hiding detail hides rows (like manual hiding, GRD-FMT-012).
- **OOXML mapping:** `row/@outlineLevel`, `row/@collapsed`, `col/@outlineLevel`; `sheetFormatPr/@outlineLevelRow`/`@outlineLevelCol`; `sheetPr/outlinePr` (`@summaryBelow`, `@summaryRight`).
- **Tier:** V1
- **Depends on:** GRD-FMT-012

### GRD-DAT-018 — Subtotal command
- **User task:** Insert subtotal rows for each group in a sorted list.
- **Behavior:** The dialog sets "At each change in" (a column), "Use function" (Sum, Count, Average, Max, Min, Product, and others), "Add subtotal to" (columns), "Replace current subtotals", "Page break between groups" and "Summary below data". It inserts SUBTOTAL formulas below each group, plus a grand total, and creates an outline. Remove All deletes them. Nested subtotals are made by running the command again with Replace unchecked.
- **UI location:** Data › Outline › Subtotal.
- **Inputs/outputs:** Inserted rows with SUBTOTAL formulas.
- **Edge cases:** Not available inside tables (convert to a range first). The data must be sorted by the grouping column first.
- **OOXML mapping:** Normal cells with SUBTOTAL formulas; outline attributes.
- **Tier:** V1
- **Depends on:** GRD-DAT-017

### GRD-DAT-019 — Multiple windows on one workbook
- **User task:** See two sheets of the same workbook at once.
- **Behavior:** New Window opens another view of the same workbook ("Book:2"). Arrange All tiles the windows. View Side by Side with Synchronous Scrolling compares two windows.
- **UI location:** View › Window.
- **Inputs/outputs:** Window views.
- **Edge cases:** Edits appear in all views of the workbook.
- **OOXML mapping:** `workbookViews/workbookView` (several).
- **Tier:** V2
- **Depends on:** SHL-WIN-001

### GRD-DAT-020 — Consolidate
- **User task:** Combine ranges from several sheets into one summary.
- **Behavior:** The dialog takes a function, a list of reference ranges, "use labels in top row and left column", and "create links to source data".
- **UI location:** Data › Data Tools › Consolidate.
- **Inputs/outputs:** Summary range.
- **Edge cases:** Links option produces an outline [UNVERIFIED].
- **OOXML mapping:** `xl/workbook.xml` › consolidation definition stored in the sheet [UNVERIFIED element].
- **Tier:** V2
- **Depends on:** GRD-FX-013

## Tables

### GRD-TBL-001 — Create table (structured range)
- **User task:** Turn a list into a table that formats, filters and grows by itself.
- **Behavior:**
  - Format as Table or Insert › Table (Ctrl+T) converts the range after confirming it, with "My table has headers"; without headers, Grid generates "Column1…".
  - The table gets a name (Table1, Table2, …, renameable under the name rules in GRD-FX-016), a style, and filter buttons.
  - Typing directly below or to the right extends the table, and formatting and formulas follow (auto-expansion; can be undone).
  - Header names are unique and are always text.
- **UI location:** Insert › Tables › Table; Home › Styles › Format as Table; Ctrl+T; Table Design tab appears when a table cell is selected.
- **Inputs/outputs:** Table definition.
- **Edge cases:** Tables cannot overlap other tables, spill ranges or merged cells. Spilled formulas are not allowed inside tables (GRD-FX-030). Duplicate header text gets a numeric suffix.
- **OOXML mapping:** `xl/tables/tableN.xml` (`table/@ref`, `@name`, `@displayName`, `@headerRowCount`, `@totalsRowCount`, `autoFilter`, `tableColumns/tableColumn/@name`); `sheetN.xml` › `tableParts/tablePart/@r:id`.
- **Tier:** MVP
- **Depends on:** GRD-DAT-004, GRD-CEL-006

### GRD-TBL-002 — Table styles and style options
- **User task:** Give a table a consistent look, for example banded rows.
- **Behavior:** A gallery of Light, Medium and Dark table styles, plus New Table Style and Clear. Options: Header Row, Total Row, Banded Rows, Banded Columns, First Column, Last Column, Filter Button. Direct cell formatting overrides the style.
- **UI location:** Table Design › Table Styles / Table Style Options.
- **Inputs/outputs:** Style name and flags.
- **Edge cases:** Built-in style artwork must be original to the product while keeping the style names for file compatibility (IP rule).
- **OOXML mapping:** `tableN.xml` › `tableStyleInfo` (`@name`, `@showFirstColumn`, `@showLastColumn`, `@showRowStripes`, `@showColumnStripes`); custom styles in `styles.xml` › `tableStyles`.
- **Tier:** MVP
- **Depends on:** GRD-TBL-001, GRD-FMT-017

### GRD-TBL-003 — Calculated columns
- **User task:** Write a formula once and have it apply to the whole column.
- **Behavior:** Entering a formula in an empty table column fills it down the whole column (typically with structured references). An undo-able Auto Correct option button offers to stop it. Later rows get the formula automatically. A cell that differs from the column formula is flagged as inconsistent.
- **UI location:** Typing in a table column; AutoCorrect Options button.
- **Inputs/outputs:** Column formula.
- **Edge cases:** Overwriting one cell makes an exception rather than breaking the column formula.
- **OOXML mapping:** `tableColumn/calculatedColumnFormula`; cell formulas also stored in `sheetData`.
- **Tier:** V1
- **Depends on:** GRD-TBL-001, GRD-FX-016

### GRD-TBL-004 — Total row
- **User task:** Add totals under a table.
- **Behavior:** The Total Row option adds a final row. Each cell has a drop-down: None, Average, Count, Count Numbers, Max, Min, Sum, StdDev, Var and More Functions. The choices use SUBTOTAL with codes 101–111, so filtered rows are ignored.
- **UI location:** Table Design › Table Style Options › Total Row; Ctrl+Shift+T [UNVERIFIED].
- **Inputs/outputs:** SUBTOTAL formulas.
- **Edge cases:** Typing directly below the total row does not extend the table.
- **OOXML mapping:** `table/@totalsRowCount`; `tableColumn/@totalsRowFunction`, `totalsRowFormula`.
- **Tier:** V1
- **Depends on:** GRD-TBL-001

### GRD-TBL-005 — Resize and convert table
- **User task:** Change a table's extent, or turn it back into a normal range.
- **Behavior:** Resize Table accepts a new range, which must overlap the old one with the header in the same row. The sizing handle can also be dragged. Convert to Range removes the table object and keeps formatting; structured references become normal references (GRD-FX-016).
- **UI location:** Table Design › Properties › Resize Table; Table Design › Tools › Convert to Range.
- **Inputs/outputs:** Table ref.
- **Edge cases:** Shrinking a table does not delete data outside the new range.
- **OOXML mapping:** `table/@ref`; part removal on convert.
- **Tier:** V1
- **Depends on:** GRD-TBL-001

### GRD-TBL-006 — Slicers for tables
- **User task:** Filter a table with clickable buttons.
- **Behavior:** Insert Slicer creates a floating panel of buttons for a column's values. Clicking a button filters the table, and multi-select is available. A slicer has its own styles, columns and size.
- **UI location:** Table Design › Tools › Insert Slicer.
- **Inputs/outputs:** Slicer object.
- **Edge cases:** A slicer and an AutoFilter on the same column stay in sync.
- **OOXML mapping:** `xl/slicers/slicerN.xml`, `xl/slicerCaches/slicerCacheN.xml` (x14/x15 extensions) [UNVERIFIED part names].
- **Tier:** V2
- **Depends on:** GRD-TBL-001

## Pivot tables

**Planner note:** pivot tables need a cached copy of the source data (pivot cache), an aggregation engine, and a layout renderer that writes cells. Full parity is large. The MVP keeps pivots from received files intact and readable, and pivot authoring starts in V1.

### GRD-PVT-001 — Display and preserve pivot tables from files
- **User task:** Open a workbook that contains pivot tables and read them.
- **Behavior:** Pivot output stored as cell values in the file is shown as is. The pivot definition and cache are kept unchanged and written back on save. Editing cells inside a pivot is refused with a message. Without V1 support, Refresh is unavailable and the pivot shows as a static, formatted range.
- **UI location:** Grid (read-only area).
- **Inputs/outputs:** Pivot parts preserved.
- **Edge cases:** Structural edits around a pivot (inserting rows through it) are refused. Data-model or OLAP pivots are preserved but never refreshed (GRD-PVT-012).
- **OOXML mapping:** `xl/pivotTables/pivotTableN.xml` (`pivotTableDefinition`, `location`); `xl/pivotCache/pivotCacheDefinitionN.xml`, `pivotCacheRecordsN.xml`; `xl/workbook.xml` › `pivotCaches`.
- **Tier:** MVP
- **Depends on:** GRD-IO-001

### GRD-PVT-002 — Create a pivot table
- **User task:** Summarize a list by categories without formulas.
- **Behavior:** Insert › PivotTable takes a source (a range or table in this workbook) and a destination (new or existing sheet). It creates an empty pivot and opens the Fields pane (GRD-PVT-003). Source data needs a single header row and no blank header cells.
- **UI location:** Insert › Tables › PivotTable.
- **Inputs/outputs:** Pivot definition and cache.
- **Edge cases:** External, data-model and Power BI sources are OUT. The reference's "Recommended PivotTables" suggestion feature is rule-based [UNVERIFIED] and is not specified.
- **OOXML mapping:** As GRD-PVT-001.
- **Tier:** V1
- **Depends on:** GRD-PVT-001

### GRD-PVT-003 — PivotTable Fields pane
- **User task:** Arrange fields to shape the summary.
- **Behavior:** A pane lists the source fields with checkboxes, a search box, and four areas: Filters, Columns, Rows and Values. Checking a field places it by type (text to Rows, dates to Columns, numbers to Values), and fields can be dragged between areas. "Defer Layout Update" batches changes.
- **UI location:** Pane at the right when a pivot cell is selected; PivotTable Analyze › Show › Field List.
- **Inputs/outputs:** Field placement.
- **Edge cases:** The same field may appear in Values more than once with different summaries.
- **OOXML mapping:** `pivotTableDefinition` › `pivotFields`, `rowFields`, `colFields`, `pageFields`, `dataFields`.
- **Tier:** V1
- **Depends on:** GRD-PVT-002

### GRD-PVT-004 — Value field settings
- **User task:** Choose how values are summarized and displayed.
- **Behavior:** "Summarize value field by": Sum (the default for numbers), Count (the default when values are text), Average, Max, Min, Product, Count Numbers, StdDev, StdDevp, Var, Varp. A custom name ("Sum of X") and a number format can be set. "Show Values As" (percent of grand, column or row total, percent of a base item, running total, difference from, rank, index) is V2.
- **UI location:** Values area field › Value Field Settings.
- **Inputs/outputs:** Data field definition.
- **Edge cases:** Text values counted as Count only.
- **OOXML mapping:** `dataFields/dataField` (`@subtotal`, `@showDataAs`, `@baseField`, `@baseItem`, `@numFmtId`, `@name`).
- **Tier:** V1
- **Depends on:** GRD-PVT-003

### GRD-PVT-005 — Refresh
- **User task:** Update a pivot after the source data changes.
- **Behavior:** Refresh rebuilds the cache from the source and redraws the pivot. Refresh All refreshes every pivot in the workbook. An option refreshes on open. Sources that are tables include new rows automatically.
- **UI location:** PivotTable Analyze › Data › Refresh (Alt+F5) / Refresh All (Ctrl+Alt+F5); context menu.
- **Inputs/outputs:** Cache and output.
- **Edge cases:** When a refresh would overwrite non-empty cells, the user is asked to confirm. Pivots whose source is not a local range are not refreshed (OUT).
- **OOXML mapping:** `pivotCacheDefinition/@refreshOnLoad`.
- **Tier:** V1
- **Depends on:** GRD-PVT-002

### GRD-PVT-006 — Pivot layout and design
- **User task:** Control the shape and look of the report.
- **Behavior:** Report Layout (Compact, Outline, Tabular, repeat item labels), Subtotals (none, top, bottom), Grand Totals (rows and/or columns), blank rows, PivotTable styles and style options.
- **UI location:** PivotTable Design tab.
- **Inputs/outputs:** Layout flags.
- **Edge cases:** none
- **OOXML mapping:** `pivotTableDefinition` (`@compact`, `@outline`, `@gridDropZones`, `@rowGrandTotals`, `@colGrandTotals`); `pivotTableStyleInfo`.
- **Tier:** V2
- **Depends on:** GRD-PVT-003

### GRD-PVT-007 — Sort and filter in pivots
- **User task:** Show the top items or a subset.
- **Behavior:** Row and column labels have drop-downs with sort, label filters, value filters (including Top 10) and item checklists. Report filters (the Filters area) select items for the whole pivot.
- **UI location:** Pivot field drop-downs.
- **Inputs/outputs:** Filter definitions.
- **Edge cases:** none
- **OOXML mapping:** `pivotTableDefinition/filters/filter`; `pivotField/items/item/@h` (hidden).
- **Tier:** V1
- **Depends on:** GRD-PVT-003

### GRD-PVT-008 — Grouping in pivots
- **User task:** Group dates by month or quarter, or numbers into ranges.
- **Behavior:** Group by date units (seconds to years) or by a numeric interval with start and end, or group selected items into a named group. Ungroup removes it.
- **UI location:** Pivot context menu › Group / Ungroup.
- **Inputs/outputs:** Group definitions in the cache.
- **Edge cases:** Automatic date grouping when a date field is added [UNVERIFIED as current default].
- **OOXML mapping:** `cacheField/fieldGroup` (`rangePr`, `groupItems`).
- **Tier:** V2
- **Depends on:** GRD-PVT-003

### GRD-PVT-009 — Calculated fields and items
- **User task:** Add computed measures to a pivot.
- **Behavior:** A calculated field is a formula over other fields (for example =Sales*0.1). A calculated item is a formula over items of a field.
- **UI location:** PivotTable Analyze › Calculations › Fields, Items & Sets.
- **Inputs/outputs:** Formulas in the cache definition.
- **Edge cases:** Calculated fields aggregate sums before applying the formula (reference behavior) [UNVERIFIED].
- **OOXML mapping:** `cacheField/@formula`; `calculatedItems`.
- **Tier:** V2
- **Depends on:** GRD-PVT-004

### GRD-PVT-010 — Slicers and timelines for pivots
- **User task:** Filter pivots with buttons or a date slider.
- **Behavior:** Slicers (button panels) and timelines (date-range sliders) are connected to one or more pivots.
- **UI location:** PivotTable Analyze › Filter.
- **Inputs/outputs:** Slicer and timeline objects.
- **Edge cases:** none
- **OOXML mapping:** Slicer and timeline parts (x14/x15 extensions) [UNVERIFIED].
- **Tier:** V2
- **Depends on:** GRD-PVT-007, GRD-TBL-006

### GRD-PVT-011 — PivotCharts
- **User task:** Chart a pivot that follows its layout and filters.
- **Behavior:** A chart bound to the pivot, with field buttons on the chart.
- **UI location:** PivotTable Analyze › Tools › PivotChart.
- **Inputs/outputs:** Chart linked to the pivot.
- **Edge cases:** none
- **OOXML mapping:** Chart part with `c:pivotSource`.
- **Tier:** V2
- **Depends on:** GRD-PVT-003, GRD-CHT-001

### GRD-PVT-012 — Data-model, external and OLAP pivots
- **User task:** Pivot data from databases or the data model.
- **Behavior:** Not supported. Such pivots in received files are preserved and displayed per GRD-PVT-001, but are never refreshed.
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** none
- **OOXML mapping:** `xl/connections.xml`, `xl/model/` parts preserved.
- **Tier:** OUT (Power Pivot, data model and external connections are excluded by the product brief)
- **Depends on:** GRD-PVT-001

## Sources
- https://support.microsoft.com/en-us/excel/sort-data-in-a-range-or-table-in-excel
- https://support.microsoft.com/en-us/excel/sort-data-using-a-custom-list
- https://support.microsoft.com/en-us/excel/get-started/filter-data-in-a-range-or-table-in-excel
- https://support.microsoft.com/en-us/office/filter-by-using-advanced-criteria-4c9222fe-8529-4cd7-a898-3f16abdff32b
- https://support.microsoft.com/en-us/office/filter-for-unique-values-or-remove-duplicate-values-ccf664b0-81d6-449b-bbe1-8daaec1e83c2
- https://support.microsoft.com/en-us/office/split-text-into-different-columns-with-the-convert-text-to-columns-wizard-30b14928-5550-41f5-97ca-7a3e9c363ed7
- https://support.microsoft.com/en-us/excel/get-started/apply-data-validation-to-cells
- https://support.microsoft.com/en-us/office/more-on-data-validation-f38dee73-9900-4ca6-9301-8a5f6e1f0c4c
- https://support.microsoft.com/en-us/office/find-or-replace-text-and-numbers-on-a-worksheet-0e304ca5-ecef-4808-b90f-fdb42f892e90
- https://support.microsoft.com/en-us/excel/get-started/freeze-panes-to-lock-rows-and-columns
- https://support.microsoft.com/en-us/excel/split-panes-to-lock-rows-or-columns-in-separate-worksheet-areas
- https://support.microsoft.com/en-us/office/insert-subtotals-in-a-list-of-data-in-a-worksheet-7881d256-b4fa-4f81-b71e-b0a3d4a52b3a
- https://support.microsoft.com/en-us/office/outline-group-data-in-a-worksheet-08ce98c4-0063-4d42-8ac7-8278c49e9aff
- https://support.microsoft.com/en-us/office/overview-of-excel-tables-7ab0bb7d-3a9e-4b56-a3c9-6c94334e492c
- https://support.microsoft.com/en-us/office/total-the-data-in-an-excel-table-6944378f-a222-4449-93d8-474386b11f20
- https://support.microsoft.com/en-us/excel/format-an-excel-table
- https://support.microsoft.com/en-us/excel/resize-a-table-by-adding-or-removing-rows-and-columns-in-excel
- https://support.microsoft.com/en-us/office/create-a-pivottable-to-analyze-worksheet-data-a9a84538-bfe9-40a9-a8e9-f99134456576
- https://support.microsoft.com/en-us/excel/overview-of-pivottables-and-pivotcharts
- https://support.microsoft.com/en-us/office/excel-specifications-and-limits-1672b34d-7043-467e-8e27-269d656771c3
- https://support.microsoft.com/en-us/accessibility/excel/keyboard-shortcuts-in-excel
