---
id: PAG-TBL
title: Page tables
app: page
tiers_present: [MVP, V1, V2]
related_files: [kb/20_page/201_text-and-paragraph.md, kb/20_page/202_styles.md, kb/20_page/207_references.md, kb/30_deck/304_tables-charts.md, kb/40_cross-cutting.md]
sources_count: 33
---

# Page tables

A Page table is a block of rows. Each row holds cells, and each cell holds paragraphs, which may include nested tables. A table grid of column widths underlies the cells. Merged cells span grid columns horizontally and rows vertically. Deck tables (`kb/30_deck/304_tables-charts.md`) use a different storage model (DrawingML), but should share the editing behavior described here.

**Planner note:** the table layout algorithm must handle the following, all of which affect fidelity with received documents:

- Fixed and AutoFit column widths.
- Preferred widths in absolute units or percent.
- Cell margins and spacing.
- Vertically merged cells.
- Rows that may or may not break across pages.
- Repeated header rows.
- Floating (text-wrapped) tables.

### PAG-TBL-001 — Insert a table
- **User task:** Add a table to organize information.
- **Behavior:** Insert › Table has four methods:
  - A grid picker: hover to choose columns × rows, then click.
  - Insert Table dialog: number of columns and rows; AutoFit behavior (fixed column width, AutoFit to contents, AutoFit to window); "Remember dimensions for new tables".
  - Draw Table: a pencil tool draws the outer border, then rows and columns. An eraser removes lines.
  - Quick Tables: a gallery of pre-filled sample tables using the product's own content.

  New tables use the default table style with single borders [UNVERIFIED default style name].
- **UI location:** Insert › Tables › Table.
- **Inputs/outputs:** New table.
- **Edge cases:** Inserting a table directly before another table merges them [UNVERIFIED]; the product inserts an empty paragraph between them. Draw Table is a pointer mode that ends with Esc.
- **OOXML mapping:** `w:tbl` › `w:tblPr`, `w:tblGrid/w:gridCol`, `w:tr` › `w:tc` › `w:p`.
- **Tier:** MVP
- **Depends on:** PAG-TXT-001

### PAG-TBL-002 — Move around and select in tables
- **User task:** Navigate and select cells, rows and columns.
- **Behavior:**
  - Tab and Shift+Tab move to the next or previous cell and select its content. Tab in the last cell adds a new row.
  - Within a row: Alt+Home and Alt+End jump to the first and last cell. Within a column: Alt+Page Up and Alt+Page Down jump to the first and last cell.
  - Selection: Shift+Arrow extends across cells. Alt+keypad 5 (with Num Lock off) selects the whole table.
  - Clicking at the left of a row selects the row; clicking above a column selects the column.
  - Ctrl+Tab inserts a tab character in a cell, and Enter inserts a paragraph.
  - Alt+Shift+Up and Alt+Shift+Down move the current row up or down.
- **UI location:** Document canvas; table move handle and resize handle.
- **Inputs/outputs:** Selection.
- **Edge cases:** Pressing Delete on a selected table clears the contents only. Backspace, or Table Layout › Delete › Table, removes the table.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-TBL-001, PAG-TXT-002

### PAG-TBL-003 — Insert and delete rows, columns and cells
- **User task:** Change the shape of a table.
- **Behavior:** Table Layout › Rows & Columns: Insert Above, Below, Left and Right. Hover insertion controls appear between rows and columns. Delete offers Cells (shift left or up, delete entire row or column), Columns, Rows and Table.
- **UI location:** Table Layout tab; context menu.
- **Inputs/outputs:** Structure edits.
- **Edge cases:** Inserting into a merged area extends the merge [UNVERIFIED]. Deleting the last cell of a row removes the row.
- **OOXML mapping:** `w:tr`, `w:tc`, `w:tblGrid` updates.
- **Tier:** MVP
- **Depends on:** PAG-TBL-001

### PAG-TBL-004 — Merge and split cells; split table
- **User task:** Create header cells that span columns, or divide cells.
- **Behavior:** Merge Cells joins adjacent selected cells, keeping all their content as separate paragraphs. Split Cells divides cells into a given number of columns and rows, with an option to merge first. Split Table divides the table above the current row (Ctrl+Shift+Enter [UNVERIFIED in a table context]).
- **UI location:** Table Layout › Merge.
- **Inputs/outputs:** Structure edits.
- **Edge cases:** Merge is unavailable for non-adjacent or non-rectangular selections.
- **OOXML mapping:** `w:tcPr/w:gridSpan` (horizontal span), `w:tcPr/w:vMerge` (`@w:val` restart | continue); legacy `w:hMerge` (read and preserve).
- **Tier:** MVP
- **Depends on:** PAG-TBL-003

### PAG-TBL-005 — Column width, row height and AutoFit
- **User task:** Size columns and rows.
- **Behavior:**
  - Columns: drag borders in the table or markers on the ruler (Alt while dragging shows measurements).
  - AutoFit Contents fits columns to their content. AutoFit Window fits the table to the page width. Fixed Column Width turns AutoFit off.
  - Distribute Rows and Distribute Columns make the selected rows or columns equal.
  - Row height is automatic, At least, or Exactly.
  - Preferred widths can be absolute or a percentage of the page.
- **UI location:** Table Layout › Cell Size; Table Properties; ruler.
- **Inputs/outputs:** Grid and size properties.
- **Edge cases:** "Exactly" row heights clip content. Cells with a preferred width of "auto" depend on the layout algorithm (Planner note).
- **OOXML mapping:** `w:tblLayout` (`@w:type` fixed | autofit); `w:tblW`, `w:tcW` (`@w:w`, `@w:type` auto | dxa | pct | nil); `w:trHeight` (`@w:val`, `@w:hRule` auto | atLeast | exact); `w:gridCol/@w:w`.
- **Tier:** MVP
- **Depends on:** PAG-TBL-001

### PAG-TBL-006 — Table Properties dialog
- **User task:** Set every table, row, column and cell option in one place.
- **Behavior:** Five tabs:
  - Table: preferred width (in units or percent), alignment (left, center, right) with indent from left, text wrapping (None or Around, with Positioning), Borders and Shading, and Options (default cell margins, cell spacing, automatic resize to fit contents).
  - Row: specify height with "row height is" (At least or Exactly); options "Allow row to break across pages" and "Repeat as header row at the top of each page".
  - Column: preferred width.
  - Cell: preferred width, vertical alignment (Top by default, Center, Bottom), and Options (cell margins, wrap text, fit text).
  - Alt Text: title and description (XCT-ACC-005).
- **UI location:** Right-click › Table Properties; Table Layout › Properties.
- **Inputs/outputs:** Table, row and cell properties.
- **Edge cases:** Mixed values across a selection show as blank. The Alt Text tab ships with XCT-ACC-005 (V1).
- **OOXML mapping:** `w:tblPr` (`w:tblW`, `w:jc`, `w:tblInd`, `w:tblpPr`, `w:tblCellMar`, `w:tblCellSpacing`, `w:tblLayout`, `w:tblCaption`, `w:tblDescription`); `w:trPr` (`w:trHeight`, `w:cantSplit`, `w:tblHeader`); `w:tcPr` (`w:tcW`, `w:vAlign` top | center | bottom, `w:tcMar`, `w:noWrap`, `w:tcFitText`).
- **Tier:** MVP
- **Depends on:** PAG-TBL-005

### PAG-TBL-007 — Header rows and rows across pages
- **User task:** Keep column headings visible on every page of a long table.
- **Behavior:** Repeat Header Rows, applied to the first row or rows, repeats them at the top of every page the table spans. Allow row to break across pages controls whether a tall row can split across a page break.
- **UI location:** Table Layout › Data › Repeat Header Rows; Table Properties › Row.
- **Inputs/outputs:** Row flags.
- **Edge cases:** Headers repeat only at automatic page breaks, not after a manual page break inside a table. Only a contiguous block starting at the first row can repeat.
- **OOXML mapping:** `w:trPr/w:tblHeader`, `w:trPr/w:cantSplit`.
- **Tier:** MVP
- **Depends on:** PAG-TBL-006, PAG-LAY-001

### PAG-TBL-008 — Table styles and style options
- **User task:** Format a table quickly and consistently.
- **Behavior:**
  - The Table Design tab shows a table style gallery with live preview. The gallery contains the product's own styles; the reference's style artwork is not reproduced.
  - Table Style Options: Header Row, Total Row, Banded Rows, First Column, Last Column, Banded Columns.
  - Users can modify table styles and create new ones (PAG-STY-006). A table style defines conditional formats for the first and last row and column, odd and even bands, and corner cells.
- **UI location:** Table Design › Table Styles; Table Style Options.
- **Inputs/outputs:** `w:tblStyle`, `w:tblLook`.
- **Edge cases:** Direct cell formatting overrides the style. Received styles are used as stored.
- **OOXML mapping:** Table style `w:style[@w:type="table"]` with `w:tblStylePr` (`@w:type` wholeTable | firstRow | lastRow | firstCol | lastCol | band1Vert | band2Vert | band1Horz | band2Horz | neCell | nwCell | seCell | swCell); `w:tblPr/w:tblStyle`, `w:tblLook`.
- **Tier:** V1
- **Depends on:** PAG-STY-001, PAG-TBL-001

### PAG-TBL-009 — Borders and shading for tables and cells
- **User task:** Draw grid lines and color cells.
- **Behavior:**
  - The Borders menu applies borders to the selection: all, outside, inside, top, bottom, left, right, inside horizontal, inside vertical, diagonals, or none.
  - The Border Painter and Border Styles set line style, width and color.
  - Shading fills cells.
  - View Gridlines shows non-printing dotted lines where there are no borders. It is a view setting for all tables.
- **UI location:** Table Design › Borders, Shading; Layout › Table › View Gridlines.
- **Inputs/outputs:** Border and shading properties.
- **Edge cases:** Conflicts between adjacent cell borders are resolved by a precedence rule [UNVERIFIED rule; see ECMA-376].
- **OOXML mapping:** `w:tblBorders`, `w:tcBorders` (`w:top`, `w:left`/`w:start`, `w:bottom`, `w:right`/`w:end`, `w:insideH`, `w:insideV`, `w:tl2br`, `w:tr2bl`), `w:shd`.
- **Tier:** MVP
- **Depends on:** PAG-TBL-001

### PAG-TBL-010 — Convert text to table and table to text
- **User task:** Turn delimited text into a table, or flatten a table.
- **Behavior:** Convert Text to Table splits the selected paragraphs into rows, and splits each row into columns at a separator: paragraphs, tabs, commas, or another character. The dialog sets the number of columns and the AutoFit behavior. Convert Table to Text joins cells with a chosen separator; rows become paragraphs.
- **UI location:** Insert › Table › Convert Text to Table; Table Layout › Data › Convert to Text.
- **Inputs/outputs:** Table ↔ text.
- **Edge cases:** Text containing commas should use tabs as the separator. Nested tables can be converted too [UNVERIFIED option].
- **OOXML mapping:** As PAG-TBL-001.
- **Tier:** V1
- **Depends on:** PAG-TBL-001

### PAG-TBL-011 — Sort table rows
- **User task:** Order table rows by a column.
- **Behavior:** Sort sorts by up to three keys (Sort by, Then by, Then by). Each key has a column, a type (Text, Number or Date) and Ascending or Descending order. The dialog has a "Header row" option, plus Options for case sensitivity, sort language and separators.
- **UI location:** Table Layout › Data › Sort; Home › Paragraph › Sort (also sorts paragraphs).
- **Inputs/outputs:** Reordered rows.
- **Edge cases:** Tables with vertically merged cells cannot be sorted [UNVERIFIED]. Collation follows the chosen language (XCT-LOC-001).
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** PAG-TBL-001, XCT-LOC-001

### PAG-TBL-012 — Formulas in table cells
- **User task:** Add simple totals or calculations in a table.
- **Behavior:**
  - Table Layout › Formula inserts a formula field with a number format, plus Paste Function and Paste Bookmark choices.
  - Positional arguments LEFT, RIGHT, ABOVE and BELOW can be used, alone or combined.
  - Functions: ABS, AND, AVERAGE, COUNT, DEFINED, FALSE, IF, INT, MAX, MIN, MOD, NOT, OR, PRODUCT, ROUND, SIGN, SUM, TRUE.
  - Cell references use A1 or RnCn style; bookmark names can also be used.
  - Results are calculated when the formula is inserted and when the document opens. F9 updates the selected fields.
  - This is a small expression language, separate from the Grid engine.
- **UI location:** Table Layout › Data › Formula.
- **Inputs/outputs:** `=` field (PAG-REF).
- **Edge cases:** MAX(ABOVE) and MIN(ABOVE) skip header rows. Results do not update automatically when a value changes.
- **OOXML mapping:** Field with instruction `= expression \# format` in `w:fldSimple` or `w:fldChar`/`w:instrText`.
- **Tier:** V2
- **Depends on:** PAG-TBL-001

### PAG-TBL-013 — Floating tables (text wrapping)
- **User task:** Let body text flow around a small table.
- **Behavior:** Text wrapping set to Around makes the table floating. Positioning sets the horizontal and vertical position relative to the column, margin or page, the distance from surrounding text, "Move with text", and "Allow overlap". Dragging the move handle repositions the table.
- **UI location:** Table Properties › Table › Text wrapping › Positioning.
- **Inputs/outputs:** Positioning properties.
- **Edge cases:** Floating tables anchored near a page bottom can move to the next page. Nested floating tables cause layout complexity.
- **OOXML mapping:** `w:tblPr/w:tblpPr` (`@w:horzAnchor`, `@w:vertAnchor`, `@w:tblpX`, `@w:tblpXSpec`, `@w:tblpY`, `@w:tblpYSpec`, `@w:leftFromText`, `@w:rightFromText`, `@w:topFromText`, `@w:bottomFromText`), `w:tblOverlap`.
- **Tier:** V1
- **Depends on:** PAG-TBL-006

### PAG-TBL-014 — Nested tables and cell text direction
- **User task:** Put a table inside a cell, or rotate text in narrow header cells.
- **Behavior:** Insert a table while the insertion point is in a cell to nest it. Text Direction rotates cell text by 90 degrees in either direction.
- **UI location:** Insert › Table (inside a cell); Table Layout › Alignment › Text Direction.
- **Inputs/outputs:** Nested `w:tbl`; cell text direction.
- **Edge cases:** Deep nesting is allowed but slows layout.
- **OOXML mapping:** `w:tc` › `w:tbl`; `w:tcPr/w:textDirection` (`@w:val` lrTb | tbRl | btLr | lrTbV | tbRlV | tbLrV and other values).
- **Tier:** V1
- **Depends on:** PAG-TBL-001

## Sources
- https://support.microsoft.com/en-us/word/training/insert-a-table
- https://support.microsoft.com/en-gb/office/create-and-format-tables-e81aa349-b006-4f8a-9806-5af9df0ac664
- https://support.microsoft.com/en-us/word/convert-text-to-a-table-or-a-table-to-text
- https://support.microsoft.com/en-us/office/set-or-change-table-properties-3237de89-b287-4379-8e0c-86d94873b2e0
- https://support.microsoft.com/en-us/word/repeat-table-header-on-subsequent-pages
- https://support.microsoft.com/en-us/word/merge-or-split-cells-in-a-table
- https://support.microsoft.com/en-us/word/split-a-table-in-word
- https://support.microsoft.com/en-us/word/set-table-cells-to-expand-with-contents-in-word
- https://support.microsoft.com/en-us/word/resize-a-table-column-or-row
- https://support.microsoft.com/en-us/word/use-a-formula-in-a-word-table
- https://support.microsoft.com/en-us/word/sum-a-column-or-row-of-numbers-in-a-table-in-word
- https://support.microsoft.com/en-us/word/sort-the-contents-of-a-table
- https://support.microsoft.com/en-us/word/delete-a-table
- https://support.microsoft.com/en-us/word/show-or-hide-gridlines-for-all-tables-in-a-document
- https://support.microsoft.com/en-us/accessibility/word/keyboard-shortcuts-in-word
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.table
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.tableproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.tablegrid
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.tablerowproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.tablecellproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.gridspan
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.verticalmerge
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.tableheader
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.cantsplit
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.tablelayoutvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.heightrulevalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.tablewidthunitvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.tablestyleoverridevalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.tablelook
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.tablepositionproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.tablecellborders
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.textdirectionvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.tablecellmargin
