# Anacleth Office guide

Anacleth Office is a light, portable office suite with three apps:

- **Anacleth Scribe**: documents (letters, reports)
- **Anacleth Table**: spreadsheets (tables, formulas, charts)
- **Anacleth Slide**: presentations

It works without the internet. Features that need the network are optional modules, off by
default.

> Status: development version (0.1). This guide describes only what is available now and
> grows with every milestone.

## Starting

Double-click the program (on Linux, `Anacleth.AppImage`). The **launcher** opens: click an
app's card to start it. Every document opens in its own window and process, so a problem in
one document does not affect the others.

## The data folder (first start)

On first start Anacleth asks where to keep its data: settings, templates, dictionaries,
auto-recovery, logs and backup copies.

- **Use this folder**: creates `AnaclethData` next to the program. This is the most portable
  choice: copy the program and the folder together (even to a USB stick) and everything comes
  with you.
- **Choose another folder…**: any folder you can write to.

The choice is remembered in `anacleth-data.txt` next to the program. If the program folder is
read-only, it is remembered in your user folder instead.

## Settings

In the launcher, the gear button at the top right.

| Setting | What it does |
| --- | --- |
| Language | Italiano or English. |
| Regional format | Italiano (1.234,5 · 16/11/2026 · `;` in formulas) or English (US); by default it follows the language. Applies to windows opened after the change. |
| Keyboard shortcuts | Shortcut scheme (for now "Office style"). |
| Data folder | Shows where the data is; **Change…** picks another folder. |
| Author | Name written into saved files; empty = your account name. |
| Recent files to remember | How many recent files to list (0 = none). |
| Backup copy | Keeps the previous version before a file is overwritten. |
| Diagnostic log | Detail level, days to keep, **Open log folder**. |

## Diagnostic log

Anacleth records what happens in one file per day, in the `logs` folder inside the data folder
(`anacleth-YYYY-MM-DD.log`). Logs help find and fix problems; they stay on your computer and
are never sent anywhere.

Levels:

- **Errors only** and **Errors and warnings**: the bare minimum.
- **Normal** (default): also the main events (start, exit, apps opened, settings changed).
- **Detailed (debug)**: also every edited cell and recalculation times.
- **Everything (trace)**: all events, including selection moves. Useful when reporting a
  problem that is hard to reproduce.

Files older than the configured number of days (14 by default; 0 keeps them all) are deleted
automatically.

When you report a problem, attach the log of the day it happened.

## Anacleth Table

### Typing in cells

- Select a cell with the mouse or the arrow keys and start typing.
- **Enter** confirms and moves down; **Tab** confirms and moves right; **Shift+Enter** and
  **Shift+Tab** go the other way.
- **F2** or double-click edits the existing content; **Esc** cancels the edit.
- **Delete** clears the cell; **Ctrl+arrows** jump to the sheet edge; **Ctrl+Home** returns
  to A1.
- The **formula bar** (at the top, next to the cell name) shows and edits the content of the
  selected cell.

What is recognized when you type:

| You type | It becomes |
| --- | --- |
| `12`, `-1.5`, `1.5E3` | number |
| `1,234.5` | number with thousands separator |
| `50%`, `12.5%` | percentage (0.5 and 0.125) |
| `$12.50`, `€ 12` | currency |
| `11/16/2026`, `11/16/26`, `2026-11-16`, `16-Nov-2026` | date |
| `11/16` | date in the current year |
| `14:30`, `14:30:15`, `2:30 PM` | time |
| `11/16/2026 14:30` | date and time |
| `TRUE` / `FALSE` | logical value |
| `'12` | text "12" (the apostrophe forces text) |
| `=…` | formula |
| anything else | text |

Numbers and dates are typed in the **regional format** chosen in Settings (see below). The
table above shows English (US); with the Italian format the comma separates decimals and
the period thousands, and dates are day/month/year.

### Formulas

Formulas start with `=`. Function names are in English; separators and decimals follow the
regional format:

| Regional format | Example |
| --- | --- |
| English (US) | `=ROUND(A1*1.22,2)`, `=IF(B2>100,"high","low")` |
| Italiano | `=ROUND(A1*1,22;2)`, `=IF(B2>100;"alto";"basso")` |

Files always store formulas in the international form, so a file made with one regional
format opens correctly with the other.

Operators, strongest first: `:` (range), minus sign, `%`, `^`, `*` `/`, `+` `-`, `&` (joins
text), comparisons `=` `<>` `<` `<=` `>` `>=`. As in Excel, `=-2^2` gives 4.

Available functions: ABS, AND, AVERAGE, CONCAT, CONCATENATE, COUNT, COUNTA, COUNTBLANK, DATE,
DAY, EXACT, FALSE, HOUR, IF, IFERROR, IFNA, INT, ISBLANK, ISERROR, ISNUMBER, ISTEXT, LEFT, LEN,
LOWER, MAX, MID, MIN, MINUTE, MOD, MONTH, NA, NOT, NOW, OR, PI, POWER, PRODUCT, RIGHT, ROUND,
ROUNDDOWN, ROUNDUP, SECOND, SIGN, SQRT, SUM, TEXT, TIME, TODAY, TRIM, TRUE, UPPER, VALUE,
WEEKDAY, YEAR.

Dates are numbers (days since 1 January 1900, as in Excel): `=A1+30` adds 30 days, `=B1-A1`
counts the days between two dates. TODAY and NOW update on every change. A simple formula
takes the format of the first cell it uses: `=A1+1` next to a date is a date, `=SUM(B1:B9)` of
amounts in dollars is in dollars.

### Number formats

In the **Home** tab, **Number** group, choose how the selected cells are shown: General,
Number, Currency, Short date, Long date, Time, Percentage, Scientific, Text, or **Custom…**
(Ctrl+1) to type a format code as in Excel. The buttons next to it apply currency,
percentage and the thousands separator, and add or remove a decimal.

A format only changes how a number is shown, not its value: `2/3` with two decimals shows
`0.67` but calculations still use 0.666…; the formula bar shows the full value.

Useful codes for custom formats (typed with a period for decimals and a comma for thousands;
Anacleth shows them in the regional format):

| Code | 1234.5 becomes | Notes |
| --- | --- | --- |
| `0.00` | 1234.50 | `0` digit always shown |
| `#,##0` | 1,235 | `#` digit only when needed; `,` thousands |
| `0.0,,"M"` | 0.0M | each trailing `,` divides by a thousand |
| `$#,##0.00;[Red]-$#,##0.00` | $1,234.50 | positive;negative sections, color |
| `0%` | 123450% | multiplies by 100 |
| `0.00E+00` | 1.23E+03 | scientific notation |
| `mm/dd/yyyy`, `mmmm d, yyyy`, `dddd` | dates | `mmm` short month, `ddd` short day |
| `h:mm:ss`, `[h]:mm` | times | `[h]` counts hours beyond 24 |
| `@` | text | what you type stays text |

Shortcuts: Ctrl+Shift+1 number, Ctrl+Shift+4 currency, Ctrl+Shift+5 percentage, Ctrl+Shift+3
date, Ctrl+Shift+\` general.

### Selecting several cells

Drag with the mouse, or use Shift+arrows or Shift+click. Formats and **Delete** apply to the
whole selection. The status bar shows the average, count and sum of the selected cells.

When you change a value, every formula that depends on it updates immediately.

### Paste Special and Format Painter

The arrow under **Paste** (Home tab, Clipboard group) opens the most common variants: only
**Formulas**, only **Values** (the results of formulas, not the formulas), **Formats**,
**All except borders**, **Column widths**, **Transpose** (rows become columns) and **Paste
link** (formulas pointing at the copied cells, which stay up to date).

**Paste special…** (Ctrl+Alt+V) opens the full dialog. Besides what to paste you can:

- pick an **operation**: Add, Subtract, Multiply or Divide combine the copied numbers with
  the ones already there (for example copy 1.22 and paste with Multiply to add VAT to a
  column of prices);
- tick **Skip blanks**: empty copied cells do not erase the destination;
- tick **Transpose**.

**Cut** cells can only be pasted whole, with Paste (Ctrl+V).

**Format Painter** (the brush) copies the font, colors, borders, alignment and number format
of the selection: one click applies it once to the cells you select next, a double click keeps
it on until you press **Esc** or click the button again.

### Merging cells

The **Merge & Center** button (Home tab, Alignment group) turns the selected cells into one
large cell with its content centered, handy for titles. Clicking it again on a merged cell splits
it. The arrow next to it also offers:

- **Merge Across**: merges each row of the selection separately;
- **Merge Cells**: merges without changing the alignment;
- **Unmerge Cells**: splits the cells again; the content stays in the top-left one.

A merged cell only keeps the upper-left value: if the other cells hold data, Anacleth asks
before discarding it. The arrow keys cross a merged cell in one step. Copy, paste, cut and
Format Painter bring merged cells along, and .xlsx files keep them.

### The Format Cells dialog

**Ctrl+1** (or Home › Cells › Format › **Format Cells…**, or *Custom…* in the number format
list) opens the dialog with every formatting option:

- **Number**: category (General, Number, Currency, Date, Time, Percentage, Scientific, Text,
  Custom) with decimals, thousands separator, currency symbol and how negative numbers
  show; a sample with the active cell's value at the top;
- **Alignment**: horizontal, vertical, indent, wrap text, merge cells;
- **Font**: font, style, size, underline, color, strikethrough, with a preview;
- **Border**: line style and color, the None/Outline/Inside presets and one button per side
  (inside lines of a selection too);
- **Fill**: background color.

The dialog shows the active cell's values; **OK** applies only what you changed to the whole
selection, and a single **Ctrl+Z** undoes it all.

### Conditional formatting

Colors cells according to their value, and the color follows when the data changes. Select
the cells and open Home › Styles › **Conditional formatting**:

- **Highlight cells rules**: greater than, less than, between, equal to, text that contains, a
  date occurring (yesterday, today, last week, this month…), duplicate or unique values. Type
  the value and pick a ready-made format (for example *Light red fill with dark red text*) or
  *Custom format…*. The value can be a number, text or a formula starting with `=` (for
  example `=$B$1`).
- **Top/bottom rules**: the top or bottom N values (or N%), values above or below average.
- **New rule…**: every type, including blanks or no blanks, errors, standard deviations from
  the average and **Use a formula**. The formula is written for the top-left cell and moves to
  the others as when copied: `=$C2="Late"` on A2:F30 colors the whole rows where column C says
  "Late".
- **Format…**: bold, italic, underline, strikethrough, text color, fill, border and number
  format. Only what you set changes; the rest of the cell stays as it is.
- **Clear rules** from the selected cells (rules are trimmed) or from the entire sheet.
- **Manage rules…**: the rules of the selection or of the sheet, with their format, range
  ("Applies to", editable) and **Stop if true**. Higher rules win when two rules change the same
  thing; when they change different things, both apply. *Up*/*Down* change the order; *Apply*
  shows the result without closing.

Every change to the rules is undone with Ctrl+Z. Rules are saved in .xlsx files and read from
Excel and LibreOffice files; data bars, color scales and icon sets come in the next step (a file
holding them is reported when it opens).

### Several sheets

A workbook can have several sheets; their tabs are at the bottom, below the grid.

- **Switching sheets**: click a tab, or press **Ctrl+Page Down** (next sheet) and **Ctrl+Page
  Up** (previous). The **☰** button on the left lists every sheet. Coming back to a sheet
  finds the selection you left there.
- **New sheet**: the **+** button adds it after the active one, **Shift+F11** inserts it
  before.
- **Renaming**: double-click the tab, type the name and press Enter (Esc cancels). A name has
  at most 31 characters, cannot contain `/ \ ? * : [ ]`, cannot begin or end with an
  apostrophe, and must differ from the other sheets' names (upper and lower case count as the
  same). Formulas using that sheet follow the new name.
- **Moving**: drag the tab to its new place. Holding **Ctrl** when you drop it makes a copy
  (named "Sheet1 (2)").
- **Tab menu** (right-click): Insert sheet, Delete, Rename, Move or copy… (pick the position
  and whether to move or copy), Tab color…, Hide, Unhide… (lists the hidden sheets).
- **Deleting** a sheet that holds data asks first: it cannot be undone, and formulas on other
  sheets that used it show `#REF!`. The last visible sheet cannot be deleted or hidden.

**Formulas across sheets.** To use a cell of another sheet, write the sheet name, an
exclamation mark and the cell: `=Sheet2!A1*2`, `=SUM(Sheet2!B2:B10)`. A name with spaces or
other signs goes between apostrophes: `='Budget 2026'!C3`. Results update when the cells of
the other sheet change. A reference to a sheet that does not exist gives `#REF!`; if you then
create or rename a sheet with that name, the formula finds it.

**Undo** covers the whole workbook: Ctrl+Z undoes the last change even if you made it on
another sheet, and shows that sheet. **Cut and paste** works from one sheet to another too:
formulas that read the moved cells follow them.

### Opening and saving

All commands are in the **File** tab at the top; hovering over a button shows a short
explanation with its shortcut.

| Command | Shortcut | What it does |
| --- | --- | --- |
| New | Ctrl+N | Opens a new empty workbook in a new window. |
| Open… | Ctrl+O | Opens an `.xlsx` or `.csv` file. If this window is still empty the file opens here, otherwise in a new window. |
| Save | Ctrl+S | Saves to the open file (the first time it asks for a name and folder). |
| Save As… | Ctrl+Shift+S or F12 | Saves with a new name or in another format. |

A dot **•** next to the file name in the top band means there are unsaved changes. If you
close the window with unsaved changes, Anacleth asks whether to save them.

**Formats.**

- **Excel (.xlsx)**: every sheet (with its order, tab color, hidden sheets and the active
  sheet), values, formulas, number formats, fonts, colors, borders, alignment, column widths,
  row heights and merged cells.
- **CSV**: plain text. Anacleth detects the encoding (UTF-8 or Windows) and the separator
  (comma, semicolon or tab) by itself. If more than one separator looks right, it asks you.
  Fields are read as if you typed them, in the regional format. Saving as CSV writes the
  values as shown, not the formulas; with the Italian format the separator is the semicolon.
  A CSV file holds one sheet: when the workbook has more, the active one is saved. A CSV
  file opens in a sheet named after the file.

**Files with content not supported yet.** If a file has content this version does not keep
(charts, images, data bars and color scales, array formulas), the status bar says so in red when it opens. If
you then save over the original, Anacleth asks first and suggests **Save As**, so the
original stays untouched.

**Safe saving.** Anacleth first writes a temporary file and replaces the original only when
it is complete: an interruption (battery, USB stick pulled out) never leaves a half-written
file.

**Backup copies.** In Settings you can turn on copies of the previous version: before every
overwrite the old file is copied to the `backup` folder inside the data folder, with date and
time in the name (for example `budget_2026-11-16_18-30-05.xlsx`).

**Recent files.** The last files opened or saved appear in the launcher (below the three
cards) and in the File tab. How many to remember is set in Settings (10 by default; 0 = none).

**Author.** Saved files list as author the name set in Settings or, when it is empty, your
account name; Anacleth reminds you of this the first time.

### Errors

| Error | Meaning |
| --- | --- |
| `#DIV/0!` | division by zero |
| `#VALUE!` | wrong kind of data (for example text in a calculation) |
| `#NAME?` | unknown function or name |
| `#NUM!` | invalid number (for example the square root of a negative number) |
| `#N/A` | value not available |

If a formula is mistyped, the cell stays in edit mode and the status bar explains the problem
in red.

**Circular reference**: if a formula depends on itself (also through other cells), the cells
involved are highlighted and the status bar lists them.
