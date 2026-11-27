---
id: GRD-CEL
title: Grid cell model, data entry, number formats and sheets
app: grid
tiers_present: [MVP, V1, V2]
related_files: [kb/10_grid/13_formula-engine.md, kb/10_grid/12_formatting.md, kb/10_grid/17_shortcuts.md, kb/10_grid/18_file-io.md, kb/40_cross-cutting.md]
sources_count: 22
---

# Grid cell model, data entry, number formats and sheets

Reference behavior is Excel for Microsoft 365 on the desktop. Keyboard bindings are listed per feature, and are collected with platform variants in `17_shortcuts.md`.

## Cell model and entry

### GRD-CEL-001 — Cell value types
- **User task:** Store numbers, text, true/false values and formula results in cells.
- **Behavior:** A cell is empty, or holds one value of a type: number (IEEE double; dates and times are numbers, GRD-FX-039), text (up to 32,767 characters, optionally with per-character formatting runs), logical (TRUE/FALSE), or error. A cell may also hold a formula whose cached result has one of these types. Formatting, notes or comments, and hyperlinks are attributes of the cell, not values.
- **UI location:** none (data model).
- **Inputs/outputs:** Cell record {value, type, formula?, style index}.
- **Edge cases:** A formula that returns "" is a text value, not an empty cell (it matters for ISBLANK and COUNTBLANK). At most 253 line feeds per cell.
- **OOXML mapping:** `xl/worksheets/sheetN.xml` › `sheetData/row/c` with `@t` = n (number), s (shared string), str (formula string), inlineStr, b (logical), e (error), d (ISO date); `c/v`; `xl/sharedStrings.xml` › `sst/si` (rich runs `r/rPr`).
- **Tier:** MVP
- **Depends on:** none

### GRD-CEL-002 — Typing into cells and committing
- **User task:** Type data quickly into many cells.
- **Behavior:** Typing in a selected cell starts entry mode and replaces its content.
  - Enter commits and moves down; Shift+Enter moves up; Tab moves right; Shift+Tab moves left.
  - Esc cancels the entry.
  - Alt+Enter inserts a line break inside the cell (Ctrl+Option+Return on macOS [UNVERIFIED]).
  - Ctrl+Enter commits the same entry to every cell of the selection.
  - The direction Enter moves in is a setting (V2 sub-option).
- **UI location:** Cell; formula bar (GRD-UI entries).
- **Inputs/outputs:** Keystrokes → cell value (parsed by GRD-CEL-003).
- **Edge cases:** Committing over a spill range anchor's neighbor is blocked (GRD-FX-030). Committing into a protected locked cell shows a message (GRD-SHT-009).
- **OOXML mapping:** none (interaction)
- **Tier:** MVP
- **Depends on:** GRD-CEL-001, GRD-CEL-003

### GRD-CEL-003 — Input parsing (automatic typing)
- **User task:** Have typed text recognized as numbers, dates, percentages or currency.
- **Behavior:**
  - Input starting with `=` is a formula (GRD-FX-001).
  - Otherwise, using the active locale (XCT-LOC-001), the input is recognized as: a number with optional thousands separators, sign, exponent or parentheses for negatives; a percentage (12%, stored as 0.12, with a Percentage format applied); currency with a known symbol (stored as a number, with a Currency format applied); a date or time in recognized patterns (stored as a serial, with a matching date or time format applied, GRD-NUM-006); a fraction such as "0 1/2"; or TRUE/FALSE.
  - Anything else is text. A leading apostrophe forces text and is not shown.
  - Numbers keep 15 significant digits (GRD-FX-037).
- **UI location:** none
- **Inputs/outputs:** Text → typed value and possibly an applied number format.
- **Edge cases:** Leading zeros are dropped from numbers ("007" becomes 7) unless the cell is Text-formatted or the input starts with an apostrophe. Long identifiers (more than 15 digits) lose digits unless entered as text. Ambiguous dates follow the locale order. Text in a Text-formatted cell is never parsed.
- **OOXML mapping:** Result stored as `c/v` with `@t`; the applied format via `c/@s` → `cellXfs`.
- **Tier:** MVP
- **Depends on:** XCT-LOC-001, GRD-NUM-006

### GRD-CEL-004 — Edit mode
- **User task:** Change part of a cell's content without retyping it.
- **Behavior:** F2, a double-click, or a click in the formula bar enters edit mode with the caret in the content. Arrow keys then move the caret instead of the selection. In edit mode inside a formula, clicking or arrowing to cells inserts references (point mode). The status bar shows the mode (Ready / Enter / Edit / Point). "Allow editing directly in cells" can be turned off, so that edits happen only in the formula bar.
- **UI location:** F2; double-click; formula bar; Settings › Grid › Editing.
- **Inputs/outputs:** none
- **Edge cases:** F4 in edit mode toggles reference style (GRD-FX-010). Esc reverts all edits made in the session.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-CEL-002

### GRD-CEL-005 — AutoComplete for cell values
- **User task:** Reuse text already typed in the same column.
- **Behavior:** While typing text, if the characters match the start of exactly one existing text entry in the contiguous column, the rest is proposed (selected). Enter accepts and continuing to type overrides. Alt+Down shows a pick list of the column's distinct text values (documented as Option+Down on macOS; the Windows binding is [UNVERIFIED]). It does not apply to numbers, dates or times. It can be turned off ("Enable AutoComplete for cell values").
- **UI location:** Cell entry; Settings › Grid › Editing.
- **Inputs/outputs:** Column text values.
- **Edge cases:** Matching ignores case, but the proposal uses the stored case [UNVERIFIED].
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** GRD-CEL-002

### GRD-CEL-006 — Selection model
- **User task:** Select the cells an action applies to.
- **Behavior:** A selection is a set of rectangular areas with one active cell.
  - Click selects a cell; drag or Shift+click selects a range; Ctrl+click adds areas.
  - Clicking a row or column header selects the whole row or column; Ctrl+A or the corner button selects all (inside a data region, Ctrl+A first selects the region).
  - Shift+arrows extend the selection; Ctrl+Shift+arrows extend to the edge of the data.
  - The Name Box shows the active cell or the size of the selection while dragging.
- **UI location:** Grid; headers; Name Box.
- **Inputs/outputs:** Selection state (saved per sheet).
- **Edge cases:** Some commands refuse multi-area selections (for example copy of non-rectangular areas) with a message. The number of selected ranges is limited to 2,048 (reference limit).
- **OOXML mapping:** `sheetView/selection` (`@activeCell`, `@sqref`, `@pane`).
- **Tier:** MVP
- **Depends on:** none

### GRD-CEL-007 — Navigation and Go To
- **User task:** Move around large sheets quickly.
- **Behavior:**
  - Arrows move one cell; Ctrl+arrows jump to the edge of the data region; Home goes to column A.
  - Ctrl+Home goes to A1, or to the top-left unfrozen cell; Ctrl+End goes to the last used cell.
  - PgUp/PgDn move one screen; Alt+PgUp/PgDn move one screen horizontally.
  - F5 or Ctrl+G opens Go To (a reference or name). Go To Special selects by type: blanks, constants, formulas, errors, visible cells only, and similar.
  - Typing a reference or name in the Name Box jumps there.
- **UI location:** Keyboard; Home › Editing › Find & Select › Go To / Go To Special; Name Box.
- **Inputs/outputs:** none
- **Edge cases:** "Last used cell" includes cells that only carry formatting. Hidden rows and columns are skipped by arrow navigation.
- **OOXML mapping:** `xl/worksheets/sheetN.xml` › `dimension/@ref` (used range hint).
- **Tier:** MVP
- **Depends on:** GRD-CEL-006

### GRD-CEL-008 — Fill handle (AutoFill)
- **User task:** Copy a value or extend a series by dragging.
- **Behavior:** The small square at the bottom-right of the selection can be dragged in any direction.
  - With one number selected, the value is copied (Ctrl while dragging switches to a series).
  - With two or more numbers selected, a linear series with their step is filled.
  - Dates and times step by day; text ending in a number increments the number ("Item 1" → "Item 2").
  - Built-in lists continue (Mon → Tue, January → February).
  - Formulas are copied with relative references adjusted (GRD-FX-010).
  - Double-clicking the handle fills down as far as the adjacent column has data.
  - Dragging with the right mouse button opens a menu of fill choices.
- **UI location:** Selection fill handle; Settings › Grid › Editing › Enable fill handle and cell drag-and-drop.
- **Inputs/outputs:** Source cells → filled cells, with values, formulas and formats.
- **Edge cases:** Dragging back into the selection clears the cells passed over. Filling over a spill or table boundary follows those features' rules (GRD-FX-030, GRD-TBL entries).
- **OOXML mapping:** none (results stored as normal cells; shared formulas may be produced, GRD-FX-010)
- **Tier:** MVP
- **Depends on:** GRD-CEL-006, GRD-FX-010

### GRD-CEL-009 — AutoFill options button
- **User task:** Change how a fill was done after the fact.
- **Behavior:** After a fill, a small button offers Copy Cells, Fill Series, Fill Formatting Only and Fill Without Formatting. For dates it also offers Fill Days, Fill Weekdays, Fill Months and Fill Years, and Flash Fill where applicable. Choosing one redoes the fill as a single undo step.
- **UI location:** Button next to the filled range.
- **Inputs/outputs:** Fill mode.
- **Edge cases:** The button disappears on the next edit.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** GRD-CEL-008

### GRD-CEL-010 — Fill Down/Right/Up/Left
- **User task:** Copy the first row or column of a selection across it.
- **Behavior:** Ctrl+D copies the top row of the selection down. Ctrl+R copies the left column to the right. Fill Up and Fill Left are in the menu. Formulas are adjusted as when copying.
- **UI location:** Home › Editing › Fill; Ctrl+D; Ctrl+R (documented in the macOS list as Ctrl+R or Cmd+R; Windows binding [UNVERIFIED]).
- **Inputs/outputs:** Selection.
- **Edge cases:** With a single cell selected, Ctrl+D copies from the cell above.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-CEL-006

### GRD-CEL-011 — Series dialog
- **User task:** Create a precise series with a chosen step or stop value.
- **Behavior:** The dialog sets series in rows or columns; type Linear, Growth, Date (day, weekday, month, year unit) or AutoFill; step value; stop value; and "Trend". In a linear series the step is added; in a growth series it multiplies. Trend fits a best-fit line or growth curve to the selected starting values.
- **UI location:** Home › Editing › Fill › Series.
- **Inputs/outputs:** Selection plus parameters.
- **Edge cases:** A stop value smaller than the start, with a positive step, fills nothing.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** GRD-CEL-008

### GRD-CEL-012 — Custom lists
- **User task:** Fill a recurring sequence of words, such as regions or team names.
- **Behavior:** Built-in lists (day names, month names, abbreviated forms, in the UI or locale language) plus user lists defined in Settings or imported from a range. AutoFill continues them, and Sort can use them as a custom order (GRD-DAT entries).
- **UI location:** Settings › Grid › Advanced › Edit Custom Lists.
- **Inputs/outputs:** Lists stored in the settings file (SHL-PRT-004), not in workbooks.
- **Edge cases:** Duplicate items within a list are allowed, but filling restarts at the first match [UNVERIFIED].
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** GRD-CEL-008, SHL-SET-001

### GRD-CEL-013 — Flash Fill
- **User task:** Fill a column by giving one or two examples of the desired result, for example joining first and last names.
- **Behavior:** After the user types an example next to existing data, the engine proposes the rest of the column as a greyed preview, which Enter accepts. Ctrl+E (Data › Flash Fill) runs it explicitly. The result is static values, not formulas. Pattern inference runs locally and is deterministic; it is a rule-learning feature, not a generative AI feature (product brief).
- **UI location:** Data › Data Tools › Flash Fill; Home › Editing › Fill › Flash Fill; Ctrl+E; Settings › "Automatically Flash Fill".
- **Inputs/outputs:** Adjacent columns plus examples → values.
- **Edge cases:** When no pattern is found, a message is shown and nothing changes. Ambiguous patterns may need a second example.
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** GRD-CEL-002

### GRD-CEL-014 — Cut, copy and paste of cells
- **User task:** Move or duplicate cell contents and formats.
- **Behavior:** Copy marks the source with a moving border (marquee) and puts the content on the clipboard (XCT-CLP-001). Paste writes values, formulas (adjusted relatively), formats, notes and validation into the destination, sized to the source; a destination that is a multiple of the source size is tiled. Cut followed by Paste moves the cells; references to them follow (GRD-FX-011), and the source is cleared at paste time. Esc clears the marquee. "Insert Copied Cells" shifts existing cells to make room.
- **UI location:** Home › Clipboard; Ctrl+X/C/V; context menu; Home › Cells › Insert › Insert Copied Cells.
- **Inputs/outputs:** Clipboard (internal format plus XCT-CLP-002 formats).
- **Edge cases:** A paste area of a different size than the source asks for confirmation [UNVERIFIED wording]. A cut source can be pasted only once. Pasting partially over a spill range or table follows their rules.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-CLP-001, GRD-FX-011

### GRD-CEL-015 — Paste Special
- **User task:** Paste only part of what was copied (values, formats, etc.).
- **Behavior:** The dialog offers what to paste: All, Formulas, Values, Formats, Comments and Notes, Validation, All using Source theme, All except borders, Column widths, Formulas and number formats, Values and number formats, All merging conditional formats. It also has the options Skip blanks (keep destination cells where the source is blank) and Transpose (swap rows and columns). The Paste drop-down offers the frequent cases as icons, with a live preview.
- **UI location:** Home › Clipboard › Paste › Paste Special; Ctrl+Alt+V; context menu.
- **Inputs/outputs:** Clipboard → destination per option.
- **Edge cases:** Transpose is unavailable when pasting into a table. Values paste the displayed results of formulas (not the formulas).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-CEL-014

### GRD-CEL-016 — Paste Special operations and Paste Link
- **User task:** Add, subtract, multiply or divide copied values into existing cells, or paste live links.
- **Behavior:** The Operation choices are None, Add, Subtract, Multiply and Divide. They combine the copied values with the destination values (destination op source). Paste Link inserts formulas that reference the source cells instead of values.
- **UI location:** Paste Special dialog.
- **Inputs/outputs:** Numeric destination values.
- **Edge cases:** Text cells are left untouched by operations [UNVERIFIED]. Division by an empty source cell is skipped rather than giving `#DIV/0!` [UNVERIFIED].
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** GRD-CEL-015

### GRD-CEL-017 — Insert and delete cells, rows and columns
- **User task:** Make room for or remove data.
- **Behavior:** Insert opens a dialog to shift cells right or down, or to insert entire rows or columns; Delete does the same with left or up. Entire-row and entire-column operations are available from the header context menu, from Ctrl++ (insert) and from Ctrl+- (delete). References, names, formats, conditional formats, validation and charts adjust (GRD-FX-011).
- **UI location:** Home › Cells › Insert / Delete; context menus; Ctrl+Shift+= (Ctrl++) and Ctrl+-.
- **Inputs/outputs:** Structure edit.
- **Edge cases:** Inserting when the last row or column contains data is refused with a message. Partial insertions that would split a table, merged cell or spill range are refused.
- **OOXML mapping:** Row and cell addresses rewritten in `sheetData`; `row/@r`, `c/@r`.
- **Tier:** MVP
- **Depends on:** GRD-FX-011

### GRD-CEL-018 — Drag-and-drop move and copy
- **User task:** Move cells by dragging their border.
- **Behavior:** Dragging the selection border moves the cells. With Ctrl held, they are copied. With Shift held, they are inserted between existing cells. Dropping onto non-empty cells asks before replacing them.
- **UI location:** Selection border; setting shared with the fill handle.
- **Inputs/outputs:** none
- **Edge cases:** Dragging to another sheet's tab with Alt held moves to that sheet [UNVERIFIED].
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** GRD-CEL-014

### GRD-CEL-019 — Clear commands
- **User task:** Remove contents, formats or notes without deleting cells.
- **Behavior:** Delete (or Backspace, which then edits) clears contents and keeps formats. Home › Clear offers Clear All, Clear Formats, Clear Contents, Clear Comments and Notes, and Clear Hyperlinks (keep or remove formatting).
- **UI location:** Home › Editing › Clear; Delete key.
- **Inputs/outputs:** none
- **Edge cases:** Clearing a non-anchor cell of a spill range is refused. Clearing the anchor removes the whole spill.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-CEL-006

### GRD-CEL-020 — Notes (cell annotations)
- **User task:** Attach a reminder to a cell.
- **Behavior:** A note is a small text box attached to a cell, shown on hover. A red corner marker shows on the cell. Notes can be shown permanently or hidden, edited, resized, formatted and deleted. Previous/next navigation steps through them. The author name comes from SHL-SET-002.
- **UI location:** Review › Notes; context menu › New Note; Shift+F2.
- **Inputs/outputs:** Note text and box geometry.
- **Edge cases:** Notes travel with copy and paste (Paste Special › Comments and Notes). Printing options are none, at end of sheet, or as displayed (XCT-PRN-001).
- **OOXML mapping:** `xl/commentsN.xml` (`comments/commentList/comment/@ref`, `authors`); legacy VML shape in `xl/drawings/vmlDrawingN.vml` for box geometry.
- **Tier:** V1
- **Depends on:** GRD-CEL-001, SHL-SET-002

### GRD-CEL-021 — Threaded comments (local)
- **User task:** Discuss a cell with replies.
- **Behavior:** In the reference, threaded comments support replies, resolve and reopen. The product can create and reply locally, with the author name from SHL-SET-002. There are no @mention notifications and no live collaboration (co-authoring is OUT). Threads in received files are always displayed and preserved.
- **UI location:** Review › Comments › New Comment; Ctrl+Shift+F2.
- **Inputs/outputs:** Comment threads.
- **Edge cases:** For backward compatibility the reference writes a placeholder legacy note alongside each thread [UNVERIFIED]; the product must preserve both.
- **OOXML mapping:** `xl/threadedComments/threadedCommentN.xml` and `xl/persons/person.xml` [UNVERIFIED part names], plus a legacy `commentsN.xml` entry.
- **Tier:** V2
- **Depends on:** GRD-CEL-020

### GRD-CEL-022 — Hyperlinks in cells
- **User task:** Link a cell to a place in the workbook, a file, or a web address.
- **Behavior:** Insert Link (Ctrl+K) sets a target (a place in this document, an existing file, a URL or an email address), display text and a ScreenTip. Clicking follows the link; workbook-internal links select the target. External targets are handed to the OS only on an explicit click; the product itself makes no network call. The link style uses the Hyperlink cell style (GRD-FMT entries).
- **UI location:** Insert › Links › Link; context menu; Ctrl+K.
- **Inputs/outputs:** Link target, display text.
- **Edge cases:** Clicking and holding selects the cell without following the link. Reference limit: 65,530 hyperlinks per sheet.
- **OOXML mapping:** `sheetN.xml` › `hyperlinks/hyperlink` (`@ref`, `@r:id`, `@location`, `@display`, `@tooltip`); external targets in the sheet `.rels` with `TargetMode="External"`.
- **Tier:** V1
- **Depends on:** GRD-CEL-001

## Number formats

### GRD-NUM-001 — Built-in number-format categories
- **User task:** Choose how numbers, dates and times are displayed.
- **Behavior:** Format Cells › Number lists the categories General, Number (decimals, thousands separator, negative style), Currency (symbol, decimals, negative style), Accounting (aligned symbol and decimals), Date (type list, locale), Time, Percentage (×100 with %), Fraction (up to one, two or three digits; halves, quarters and so on), Scientific (E+n), Text (displays as entered, no parsing), Special (locale-specific, for example ZIP code and phone number) and Custom (edit a code, GRD-NUM-003). A format changes only the display, never the stored value.
- **UI location:** Home › Number group (format drop-down); Format Cells (Ctrl+1) › Number tab; context menu › Format Cells.
- **Inputs/outputs:** Format code per cell.
- **Edge cases:** Formatting a cell as Percentage and then typing a number multiplies only values typed below 1 [UNVERIFIED as current behavior]. Special formats differ by locale.
- **OOXML mapping:** `xl/styles.xml` › `cellXfs/xf/@numFmtId`; built-in ids (0–49 range) need no `numFmt` element; custom codes use `numFmts/numFmt` (`@numFmtId` ≥ 164, `@formatCode`).
- **Tier:** MVP
- **Depends on:** GRD-CEL-001

### GRD-NUM-002 — General format display rules
- **User task:** See typed numbers sensibly without choosing a format.
- **Behavior:** General shows numbers as typed, with up to the cell width. Numbers of 12 or more digits switch to scientific notation. When the column is too narrow, decimals are rounded to fit (25.76 shows as 26). Numbers that cannot fit even in scientific form, and dates or times that do not fit, show as `#####`.
- **UI location:** Cell display.
- **Inputs/outputs:** Value plus column width → displayed text.
- **Edge cases:** Negative dates or times in the 1900 system show `#####`. Display text depends on the font metrics (XCT-FNT-001).
- **OOXML mapping:** `numFmtId="0"`.
- **Tier:** MVP
- **Depends on:** GRD-NUM-001

### GRD-NUM-003 — Custom number-format grammar
- **User task:** Define exactly how values look (for example leading zeros, units, color for negatives).
- **Behavior:** A code has up to four `;`-separated sections: positive; negative; zero; text. With two sections, the first covers positive numbers and zero.
  - Digit placeholders: `0` (shows insignificant zeros), `#` (does not), `?` (pads with spaces to align decimals). Also `.` (decimal point), `,` (thousands separator, or ÷1000 scaling when it trails the placeholders), `%` (×100) and `E+`/`E-` (scientific).
  - Literals: in quotes or after `\`. `_x` adds a space the width of x; `*x` repeats x to fill the cell; `@` stands for the text value.
  - Colors: `[Red]` and the other 7 named colors (`[Black] [Blue] [Cyan] [Green] [Magenta] [White] [Yellow]`), plus `[ColorN]`, must come first in a section.
  - Conditions: `[<=100]` style, for example `[Red][<=100];[Blue][>100]`.
  - Locale and currency tags: `[$€-x-euro2]`, `[$-410]`.
  - Date and time codes: GRD-NUM-004.
- **UI location:** Format Cells › Number › Custom (type box plus list of existing codes).
- **Inputs/outputs:** Code text → renderer.
- **Edge cases:** Invalid codes are rejected with a message. Codes are stored in invariant form (`.` and `,` mean decimal and group whatever the locale) [UNVERIFIED]. A workbook can hold between 200 and 250 custom formats depending on the language version (reference limit).
- **OOXML mapping:** `numFmts/numFmt/@formatCode` (ECMA-376 Part 1 §18.8.31 [UNVERIFIED section number]).
- **Tier:** MVP
- **Depends on:** GRD-NUM-001

### GRD-NUM-004 — Date and time format codes
- **User task:** Display dates and times in any arrangement.
- **Behavior:**
  - Date codes: `d dd ddd dddd` (day, zero-padded day, short and long weekday names), `m mm mmm mmmm mmmmm` (month: number, padded, short, long, first letter), `yy yyyy`.
  - Time codes: `h hh` hours, `m mm` minutes (read as minutes when next to h or s), `s ss` seconds, and `.0`/`.00` fractions of a second.
  - `AM/PM` and `A/P` switch to a 12-hour clock.
  - Elapsed time: `[h]`, `[m]` and `[s]` show totals beyond 24 h or 60 min (for example `[h]:mm` shows 1:02 for 62 minutes).
  - Weekday and month names follow the locale tag or the active locale (XCT-LOC-001).
- **UI location:** Format Cells › Number › Date / Time / Custom.
- **Inputs/outputs:** Serial → text.
- **Edge cases:** "m" is ambiguous; the month/minute rule is by position. Values before the epoch show `#####`. The 1900 leap-year day displays as 29-Feb-1900 (GRD-FX-039).
- **OOXML mapping:** `numFmt/@formatCode`; built-in date ids (14–22 and others) render locale-dependently [UNVERIFIED id list].
- **Tier:** MVP
- **Depends on:** GRD-NUM-003, GRD-FX-039

### GRD-NUM-005 — Quick number-format buttons
- **User task:** Apply common formats with one click.
- **Behavior:** The Home › Number group has a format drop-down (General, Number, Currency, Accounting, Short Date, Long Date, Time, Percentage, Fraction, Scientific, Text), an Accounting button with currency choices, Percent Style, Comma Style, and Increase and Decrease Decimal (which add or remove one decimal place to or from the current code).
- **UI location:** Home › Number; Ctrl+Shift+1…6 style shortcuts (`17_shortcuts.md`).
- **Inputs/outputs:** Format change.
- **Edge cases:** Increase Decimal on a General cell bases the change on the displayed value.
- **OOXML mapping:** as GRD-NUM-001
- **Tier:** MVP
- **Depends on:** GRD-NUM-001

### GRD-NUM-006 — Formats applied automatically on entry
- **User task:** Get a sensible format when typing a date, percentage or currency.
- **Behavior:** When a General cell receives input recognized as a date, time, percentage, currency or scientific number (GRD-CEL-003), Grid sets a matching format. Formulas whose result is a date (for example =TODAY()) also get a date format when the cell was General.
- **UI location:** none
- **Inputs/outputs:** Format assignment.
- **Edge cases:** Cells already given a non-General format keep it.
- **OOXML mapping:** `cellXfs` entry selected.
- **Tier:** MVP
- **Depends on:** GRD-NUM-001

### GRD-NUM-007 — Text format and numbers stored as text
- **User task:** Keep identifiers like postal codes exactly as typed, and fix numbers imported as text.
- **Behavior:** The Text format (`@`) makes later input stay text. Cells holding numeric-looking text get an error-check indicator ("Number stored as text") with a Convert to Number action (GRD-FX-045).
- **UI location:** Number format list; error-check menu.
- **Inputs/outputs:** none
- **Edge cases:** Applying Text to cells that already hold numbers does not convert them until they are re-entered.
- **OOXML mapping:** `numFmtId="49"` (`@`) [UNVERIFIED id].
- **Tier:** V1
- **Depends on:** GRD-NUM-001, GRD-FX-045

## Sheets

### GRD-SHT-001 — Workbook sheets: insert and delete
- **User task:** Organize data across several sheets.
- **Behavior:** A workbook has an ordered list of worksheets, plus chart sheets in V2 (GRD-SHT-008). New Sheet (the + button after the tabs, Shift+F11, or Home › Insert › Insert Sheet) adds a sheet named "SheetN". Delete Sheet removes it after a confirmation when it has data, and the deletion cannot be undone in the reference [UNVERIFIED for current versions]. A new workbook has the number of sheets set in SHL-SET-005 (reference default: 1).
- **UI location:** Sheet tab bar; Home › Cells › Insert/Delete; tab context menu.
- **Inputs/outputs:** Sheet list.
- **Edge cases:** The last visible sheet cannot be deleted or hidden. References to a deleted sheet become `#REF!` (GRD-FX-024).
- **OOXML mapping:** `xl/workbook.xml` › `sheets/sheet` (`@name`, `@sheetId`, `@r:id`); one `xl/worksheets/sheetN.xml` part per sheet.
- **Tier:** MVP
- **Depends on:** none

### GRD-SHT-002 — Rename sheets
- **User task:** Give sheets meaningful names.
- **Behavior:** Double-click the tab, or use the context menu › Rename, then type. Names must be 1–31 characters, must not contain `/ \ ? * : [ ]`, must not begin or end with an apostrophe, and must not be "History" (reserved). Names are unique, compared without regard to case. Formulas referencing the sheet are updated.
- **UI location:** Tab double-click; tab context menu; Home › Cells › Format › Rename Sheet.
- **Inputs/outputs:** Sheet name.
- **Edge cases:** Invalid input shows a message and keeps the old name.
- **OOXML mapping:** `sheet/@name`
- **Tier:** MVP
- **Depends on:** GRD-SHT-001

### GRD-SHT-003 — Move and copy sheets
- **User task:** Reorder sheets or duplicate one.
- **Behavior:** Dragging a tab reorders sheets; Ctrl+drag copies (the copy is named "Name (2)"). The Move or Copy dialog picks a target position, possibly in another open workbook, with a "Create a copy" checkbox. Copies duplicate contents, formats, sheet-scoped names, charts and settings.
- **UI location:** Tab drag; tab context menu › Move or Copy.
- **Inputs/outputs:** Sheet order.
- **Edge cases:** Copying to another workbook with conflicting style or name definitions asks how to resolve them [UNVERIFIED wording]. 3-D references adjust (GRD-FX-013).
- **OOXML mapping:** Order of `sheets/sheet` elements.
- **Tier:** MVP
- **Depends on:** GRD-SHT-001

### GRD-SHT-004 — Hide and unhide sheets
- **User task:** Keep helper sheets out of view.
- **Behavior:** Hide removes the tab from the bar; formulas can still reference the sheet. Unhide opens a list of hidden sheets to restore. "Very hidden" sheets (set only programmatically in the reference) are not listed but are preserved on save.
- **UI location:** Tab context menu › Hide / Unhide; Home › Format › Hide & Unhide.
- **Inputs/outputs:** Sheet state.
- **Edge cases:** At least one sheet must stay visible.
- **OOXML mapping:** `sheet/@state` = visible | hidden | veryHidden.
- **Tier:** V1
- **Depends on:** GRD-SHT-001

### GRD-SHT-005 — Tab color
- **User task:** Color-code sheets.
- **Behavior:** Tab Color picks a theme or standard color, or No Color. The active tab shows the color as an underline, other tabs as fill.
- **UI location:** Tab context menu › Tab Color.
- **Inputs/outputs:** Color.
- **Edge cases:** none
- **OOXML mapping:** `sheetN.xml` › `sheetPr/tabColor` (`@rgb` or `@theme`/`@tint`).
- **Tier:** V1
- **Depends on:** GRD-SHT-001

### GRD-SHT-006 — Grouped sheets
- **User task:** Make the same edit on several sheets at once.
- **Behavior:** Ctrl+click or Shift+click on tabs selects several sheets. The title bar shows "[Group]", and typing, formatting and structure edits apply to every selected sheet. Clicking an unselected tab ungroups.
- **UI location:** Tab bar; tab context menu › Select All Sheets / Ungroup Sheets.
- **Inputs/outputs:** none
- **Edge cases:** Some commands are disabled in group mode, for example tables, conditional formatting and sorting [UNVERIFIED list].
- **OOXML mapping:** `sheetView/@tabSelected` on each selected sheet.
- **Tier:** V2
- **Depends on:** GRD-SHT-001

### GRD-SHT-007 — Sheet navigation
- **User task:** Switch sheets in large workbooks.
- **Behavior:** Ctrl+PgDn and Ctrl+PgUp go to the next and previous sheet. Scroll arrows sit at the left of the tab bar, and right-clicking them lists all sheets to jump to. The splitter between the tabs and the horizontal scroll bar can be dragged.
- **UI location:** Tab bar.
- **Inputs/outputs:** Active sheet (saved).
- **Edge cases:** Hidden sheets are skipped.
- **OOXML mapping:** `workbookView/@activeTab`, `@firstSheet`, `@tabRatio`.
- **Tier:** MVP
- **Depends on:** GRD-SHT-001

### GRD-SHT-008 — Chart sheets
- **User task:** Give a chart a whole sheet.
- **Behavior:** A chart sheet holds only one chart, sized to the window and the page. It is created by Move Chart › New sheet, or by F11 on data.
- **UI location:** Chart Design › Location › Move Chart; F11.
- **Inputs/outputs:** Chart.
- **Edge cases:** Chart sheets have no cells. Formulas cannot reference them.
- **OOXML mapping:** `xl/chartsheets/sheetN.xml` with a drawing relationship to the chart part.
- **Tier:** V2
- **Depends on:** GRD-SHT-001, GRD-CHT-001

### GRD-SHT-009 — Protect sheet
- **User task:** Prevent accidental changes to formulas or layout.
- **Behavior:** Protect Sheet, with an optional password, blocks edits to cells whose format is Locked (the default for all cells; GRD-FMT entries). Checkboxes allow selected actions: select locked or unlocked cells, format cells, rows or columns, insert or delete rows or columns, sort, use AutoFilter, edit objects and similar. Unprotect requires the password.
- **UI location:** Review › Protect › Protect Sheet; Home › Format › Protect Sheet.
- **Inputs/outputs:** Protection flags; password hash.
- **Edge cases:** This is not encryption; it is an editing restriction only. Protection with a lost password stays enforced. Strong hashes in received files must be verified with the same algorithm (OOXML agile hash) [UNVERIFIED parameters].
- **OOXML mapping:** `sheetN.xml` › `sheetProtection` (`@sheet`, `@algorithmName`, `@hashValue`, `@saltValue`, `@spinCount`, action flags).
- **Tier:** V1
- **Depends on:** GRD-SHT-001, GRD-FMT-010

### GRD-SHT-010 — Protect workbook structure
- **User task:** Prevent adding, deleting, renaming or moving sheets.
- **Behavior:** Protect Workbook with an optional password locks the sheet structure.
- **UI location:** Review › Protect › Protect Workbook.
- **Inputs/outputs:** Flag; password hash.
- **Edge cases:** File encryption with a password to open is a separate feature (GRD-IO entries).
- **OOXML mapping:** `xl/workbook.xml` › `workbookProtection` (`@lockStructure`, hash attributes).
- **Tier:** V1
- **Depends on:** GRD-SHT-001

## Sources
- https://support.microsoft.com/en-us/office/enter-data-manually-in-worksheet-cells-c798181d-d75a-41b1-92ad-6c0800f80038
- https://support.microsoft.com/en-us/office/turn-automatic-completion-of-cell-entries-on-or-off-0f4aa749-b927-4ea7-adaa-86f8d4f9fe20
- https://support.microsoft.com/en-us/excel/edit-cell-contents
- https://support.microsoft.com/en-us/office/fill-data-automatically-in-worksheet-cells-74e31bdd-d993-45da-aa82-35a236c5b5db
- https://support.microsoft.com/en-us/excel/enter-a-series-of-numbers-dates-or-other-items
- https://support.microsoft.com/en-us/excel/project-values-in-a-series
- https://support.microsoft.com/en-us/office/using-flash-fill-in-excel-3f9bcf1e-db93-4890-94a0-1578341f73f7
- https://support.microsoft.com/en-us/excel/paste-options
- https://support.microsoft.com/en-us/excel/move-or-copy-cells-rows-and-columns
- https://support.microsoft.com/en-us/excel/insert-comments-and-notes-in-excel
- https://support.microsoft.com/en-us/office/the-difference-between-threaded-comments-and-notes-75a51eec-4092-42ab-abf8-7669077b7be3
- https://support.microsoft.com/en-us/excel/get-started/available-number-formats-in-excel
- https://support.microsoft.com/en-us/excel/review-guidelines-for-customizing-a-number-format
- https://support.microsoft.com/en-US/Excel/format-numbers-as-dates-or-times
- https://support.microsoft.com/en-us/excel/using-a-custom-number-format-to-display-leading-zeros
- https://support.microsoft.com/en-us/excel/get-started/insert-or-delete-a-worksheet
- https://support.microsoft.com/en-us/office/rename-a-worksheet-3f1f7148-ee83-404d-8ef0-9ff99fbad1f9
- https://support.microsoft.com/en-us/excel/get-started/move-or-copy-worksheets-or-worksheet-data
- https://support.microsoft.com/en-us/office/hide-or-show-worksheets-or-workbooks-69f2701a-21f5-4186-87d7-341a8cf53344
- https://support.microsoft.com/en-us/office/add-a-background-color-to-a-sheet-tab-440b28f2-3146-4dca-95df-3b9d43acbe59
- https://support.microsoft.com/en-us/office/excel-specifications-and-limits-1672b34d-7043-467e-8e27-269d656771c3
- https://support.microsoft.com/en-us/accessibility/excel/keyboard-shortcuts-in-excel
