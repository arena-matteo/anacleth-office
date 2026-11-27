---
id: GRD-FMT
title: Grid formatting, cell styles, themes and conditional formatting
app: grid
tiers_present: [MVP, V1, V2]
related_files: [kb/10_grid/11_cell-model-data-entry.md, kb/10_grid/10_ui-layout.md, kb/10_grid/15_data-tools.md, kb/40_cross-cutting.md]
sources_count: 15
---

# Grid formatting, cell styles, themes and conditional formatting

Formatting never changes stored values. The Format Cells dialog has the tabs Number (GRD-NUM entries), Alignment, Font, Border, Fill and Protection. Its wireframe is in `10_ui-layout.md`.

**Planner note:** OOXML stores formatting as indexed tables in `xl/styles.xml` (fonts, fills, borders, number formats, cell formats `cellXfs`, named style formats `cellStyleXfs`, differential formats `dxfs`). Cells point to a `cellXfs` index. The in-memory model must deduplicate format combinations, and must re-export a consistent table that respects the reference limit of about 65,490 unique formats.

## Cell formatting

### GRD-FMT-001 — Font formatting
- **User task:** Emphasize or style cell text.
- **Behavior:** Sets font family (XCT-FNT-001), size, bold, italic, underline (single, double, single accounting, double accounting), strikethrough, superscript, subscript and font color (theme, standard or custom RGB) for the whole cell. Increase and Decrease Font Size step through the size list.
- **UI location:** Home › Font group; Format Cells › Font; Ctrl+B / Ctrl+I / Ctrl+U; Ctrl+5 (strikethrough); mini toolbar.
- **Inputs/outputs:** Font attributes.
- **Edge cases:** A missing font is substituted for display and the name is kept (XCT-FNT-002). Theme fonts ("Body", "Headings") follow theme changes (GRD-FMT-017).
- **OOXML mapping:** `xl/styles.xml` › `fonts/font` (`b`, `i`, `u/@val`, `strike`, `vertAlign`, `sz`, `color`, `name`, `scheme`), referenced by `cellXfs/xf/@fontId`.
- **Tier:** MVP
- **Depends on:** XCT-FNT-001

### GRD-FMT-002 — Rich text inside a cell
- **User task:** Format part of a cell's text differently (for example one bold word).
- **Behavior:** In edit mode, a selected run of characters can get its own font attributes. The cell then holds formatted runs. Formulas return plain text and cannot carry runs.
- **UI location:** Edit mode plus the Font group or the mini toolbar.
- **Inputs/outputs:** Text runs.
- **Edge cases:** Copying a rich-text cell as values keeps the runs [UNVERIFIED]. Runs are lost when the cell is overwritten.
- **OOXML mapping:** `sharedStrings.xml` › `si/r/rPr` + `si/r/t` (or `is/r` for inline strings).
- **Tier:** V1
- **Depends on:** GRD-FMT-001, GRD-CEL-001

### GRD-FMT-003 — Solid fill (cell shading)
- **User task:** Color a cell's background.
- **Behavior:** Fill Color applies a solid theme, standard or custom color. "No Fill" removes it. Fill overrides gridline display for that cell.
- **UI location:** Home › Font › Fill Color; Format Cells › Fill.
- **Inputs/outputs:** Fill color.
- **Edge cases:** Theme-color fills change when the theme changes.
- **OOXML mapping:** `fills/fill/patternFill[@patternType="solid"]/fgColor`; `xf/@fillId`.
- **Tier:** MVP
- **Depends on:** GRD-FMT-014

### GRD-FMT-004 — Pattern and gradient fills
- **User task:** Use hatching or two-color gradients as a background.
- **Behavior:** Format Cells › Fill offers pattern style and pattern color (the reference's pattern set), and Fill Effects for two-color gradients with a shading style and variant.
- **UI location:** Format Cells › Fill › Pattern / Fill Effects.
- **Inputs/outputs:** Pattern or gradient definition.
- **Edge cases:** Patterns must print in black and white legibly.
- **OOXML mapping:** `patternFill/@patternType` (for example `gray125`, `darkHorizontal`); `gradientFill` (`@type`, `@degree`, `stop`).
- **Tier:** V2
- **Depends on:** GRD-FMT-003

### GRD-FMT-005 — Borders
- **User task:** Draw lines around or between cells.
- **Behavior:** The Borders drop-down offers presets (bottom, top, left, right, no border, all borders, outside borders, thick outside, double bottom, top and bottom combinations), Draw Border, Draw Border Grid, Erase Border, line color and line style. The button reapplies the last used style. Format Cells › Border sets line style and color per edge, inside lines and both diagonals. A border on a shared edge belongs visually to both cells.
- **UI location:** Home › Font › Borders; Format Cells › Border; Ctrl+Shift+& (outline), Ctrl+Shift+_ (remove).
- **Inputs/outputs:** Edge styles (thin, medium, thick, dashed, dotted, double, hair, and others).
- **Edge cases:** Merged cells take the border of the merged rectangle. Conflicting borders on adjacent cells follow a precedence rule [UNVERIFIED reference rule].
- **OOXML mapping:** `borders/border` (`left`, `right`, `top`, `bottom`, `diagonal` with `@style` and `color`; `@diagonalUp`/`@diagonalDown`); `xf/@borderId`.
- **Tier:** MVP
- **Depends on:** GRD-FMT-014

### GRD-FMT-006 — Alignment and indent
- **User task:** Position content inside cells.
- **Behavior:**
  - Horizontal: General (text left, numbers right, logical and error values centered), Left (with indent), Center, Right (with indent), Fill, Justify, Center Across Selection, Distributed (with indent).
  - Vertical: Top, Center, Bottom, Justify, Distributed.
  - The indent is in character widths. Increase and Decrease Indent buttons change it.
- **UI location:** Home › Alignment group; Format Cells › Alignment.
- **Inputs/outputs:** Alignment attributes.
- **Edge cases:** Center Across Selection visually centers over empty neighboring cells without merging them. Text overflows into empty neighbors unless wrap or a non-General alignment prevents it.
- **OOXML mapping:** `xf/alignment` (`@horizontal`, `@vertical`, `@indent`, `@justifyLastLine`); `xf/@applyAlignment`.
- **Tier:** MVP
- **Depends on:** GRD-FMT-014

### GRD-FMT-007 — Wrap text and shrink to fit
- **User task:** Show long text inside the cell width.
- **Behavior:** Wrap Text breaks lines at the column width. The number of lines depends on width and content, and the row height grows automatically unless it was set manually. Shrink to Fit reduces the displayed font size so the content fits on one line; the stored font size is unchanged. The two are mutually exclusive.
- **UI location:** Home › Alignment › Wrap Text; Format Cells › Alignment › Text control.
- **Inputs/outputs:** Flags.
- **Edge cases:** Wrapped text in a merged cell does not auto-fit the row (GRD-FMT-011). A manual line break (Alt+Enter) forces wrapping [UNVERIFIED that wrap is switched on automatically].
- **OOXML mapping:** `alignment/@wrapText`, `@shrinkToFit`.
- **Tier:** MVP
- **Depends on:** GRD-FMT-006

### GRD-FMT-008 — Text orientation
- **User task:** Rotate headers to save width.
- **Behavior:** Text can be rotated from −90° to +90°. Positive values run from lower left to upper right. Vertical stacked text shows characters one above the other. Presets are Angle Counterclockwise, Angle Clockwise, Vertical Text, Rotate Text Up and Rotate Text Down. Text direction (context, left-to-right, right-to-left) is set per cell for bidirectional text (XCT-LOC-006).
- **UI location:** Home › Alignment › Orientation; Format Cells › Alignment › Orientation.
- **Inputs/outputs:** Rotation degrees.
- **Edge cases:** Rotated text affects AutoFit height. Borders on rotated headers follow the rotation in the reference [UNVERIFIED].
- **OOXML mapping:** `alignment/@textRotation` (0–90, 91–180 for negative angles, 255 = vertical stacked); `alignment/@readingOrder`.
- **Tier:** V1
- **Depends on:** GRD-FMT-006

### GRD-FMT-009 — Merge and unmerge cells
- **User task:** Make one large cell spanning several, for example a title.
- **Behavior:**
  - Merge & Center merges the selection and centers the content. Merge Across merges each row of the selection separately. Merge Cells merges without changing alignment. Unmerge Cells splits the merge.
  - Only the upper-left value is kept (upper-right in right-to-left sheets). Merging data in other cells warns that it will be discarded.
  - After unmerging, the value stays in the top-left cell.
- **UI location:** Home › Alignment › Merge & Center drop-down; Format Cells › Alignment › Merge cells.
- **Inputs/outputs:** Merged-area list.
- **Edge cases:** Merged cells block spills (GRD-FX-026), sorting of partial ranges (GRD-DAT entries), table creation and AutoFit. Find can locate merged cells via a format search (XCT-FND-001).
- **OOXML mapping:** `sheetN.xml` › `mergeCells/mergeCell/@ref`.
- **Tier:** MVP
- **Depends on:** GRD-CEL-006

### GRD-FMT-010 — Cell protection attributes (Locked, Hidden)
- **User task:** Choose which cells stay editable and which formulas are concealed when the sheet is protected.
- **Behavior:** Every cell is Locked by default. Unlocking a cell lets users edit it under sheet protection. Hidden conceals the formula in the formula bar under protection. These flags have no effect until the sheet is protected (GRD-SHT-009).
- **UI location:** Format Cells › Protection; Home › Format › Lock Cell.
- **Inputs/outputs:** Two flags.
- **Edge cases:** none
- **OOXML mapping:** `xf/protection` (`@locked`, `@hidden`); `xf/@applyProtection`.
- **Tier:** V1
- **Depends on:** GRD-FMT-014

### GRD-FMT-011 — Column width and row height
- **User task:** Make columns and rows fit their content.
- **Behavior:**
  - Column widths are measured in characters of the default font: default 8.43, maximum 255, 0 = hidden. Row heights are in points: default 15, maximum 409.
  - Widths and heights can be set by dragging header boundaries, by a dialog (Format › Column Width / Row Height), by AutoFit (double-click the boundary, or Format › AutoFit Column Width / AutoFit Row Height), or with Default Width for the sheet.
  - Rows auto-fit to wrapped text and larger fonts unless the height was set manually.
  - The UI shows widths in characters and pixels, and heights in points and pixels.
- **UI location:** Header boundaries; Home › Cells › Format › Cell Size.
- **Inputs/outputs:** Width and height values.
- **Edge cases:** AutoFit ignores merged cells. Width-to-pixel conversion depends on the default font's maximum digit width, which the Planner must replicate for layout fidelity (see OQ list).
- **OOXML mapping:** `sheetN.xml` › `cols/col` (`@min`, `@max`, `@width`, `@customWidth`, `@bestFit`); `row/@ht`, `@customHeight`; `sheetFormatPr` (`@defaultColWidth`, `@baseColWidth`, `@defaultRowHeight`).
- **Tier:** MVP
- **Depends on:** XCT-FNT-001

### GRD-FMT-012 — Hide and unhide rows and columns
- **User task:** Temporarily remove rows or columns from view.
- **Behavior:** Hide sets the width or height to hidden. A double line in the headers marks hidden ranges. Unhide (or double-clicking the double line) restores the width or height. To unhide row 1 or column A, select it via the Name Box or by selecting across it.
- **UI location:** Header context menu › Hide / Unhide; Home › Format › Hide & Unhide; Ctrl+9 / Ctrl+0 (hide rows / columns), Ctrl+Shift+9 (unhide rows).
- **Inputs/outputs:** Hidden flags.
- **Edge cases:** Hidden cells are still calculated. SUBTOTAL 101–111 and AGGREGATE can ignore them. Copying a range copies hidden cells too, unless "visible cells only" is selected (GRD-CEL-007).
- **OOXML mapping:** `col/@hidden`, `row/@hidden`.
- **Tier:** MVP
- **Depends on:** GRD-FMT-011

### GRD-FMT-013 — Format Painter
- **User task:** Copy formatting from one place to another.
- **Behavior:** Clicking Format Painter copies the source selection's formatting (font, fill, borders, number format, alignment, protection and conditional formats) and applies it once to the next selection. Double-clicking keeps it active until Esc or another click on the button.
- **UI location:** Home › Clipboard › Format Painter.
- **Inputs/outputs:** Format set.
- **Edge cases:** Painting a multi-cell source over a larger target tiles the pattern. Column widths are copied only when whole columns are painted [UNVERIFIED].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-FMT-014

### GRD-FMT-014 — Format Cells dialog
- **User task:** Access every cell-format option in one place.
- **Behavior:** A modal dialog with the tabs Number, Alignment, Font, Border, Fill and Protection. Each tab shows the selection's current values; mixed values are shown as indeterminate. OK applies all changed attributes as one undo step.
- **UI location:** Ctrl+1; Home › Cells › Format › Format Cells; context menu › Format Cells; group dialog launchers.
- **Inputs/outputs:** Format attributes.
- **Edge cases:** Opening the dialog on a multi-area selection applies to all areas.
- **OOXML mapping:** `cellXfs/xf` attributes.
- **Tier:** MVP
- **Depends on:** GRD-CEL-006

## Styles and themes

### GRD-FMT-015 — Normal style and default formatting
- **User task:** Have new cells use the workbook's default font and alignment.
- **Behavior:** Every cell starts from the "Normal" style, which defines the default font (theme body font by default), size, alignment, number format and borders. Changing Normal reformats every cell that has not overridden those attributes. The Normal font also defines the column-width unit.
- **UI location:** Home › Styles › Cell Styles › right-click Normal › Modify.
- **Inputs/outputs:** Base style.
- **Edge cases:** Normal cannot be deleted.
- **OOXML mapping:** `cellStyles/cellStyle[@builtinId="0"]` → `cellStyleXfs/xf`; `cellXfs/xf/@xfId`.
- **Tier:** MVP
- **Depends on:** GRD-FMT-001

### GRD-FMT-016 — Cell styles gallery
- **User task:** Apply consistent named formats such as "Heading 1", "Good" or "Currency".
- **Behavior:**
  - The gallery groups built-in styles: Good, Bad and Neutral; Data and Model; Titles and Headings; Themed Cell Styles; Number Format.
  - A style bundles any of number format, alignment, font, border, fill and protection, and a cell reflects the categories the style includes.
  - New Cell Style creates a style from the current cell. Right-click offers Modify, Duplicate and Delete; deleting a style removes it from its cells. Merge Styles copies styles from another open workbook.
  - Themed styles follow the theme (GRD-FMT-017).
- **UI location:** Home › Styles › Cell Styles.
- **Inputs/outputs:** Named style definitions.
- **Edge cases:** Formatting applied directly after a style overrides it. Applying Normal removes the style but keeps the style definition.
- **OOXML mapping:** `cellStyles/cellStyle` (`@name`, `@xfId`, `@builtinId`, `@customBuiltin`); `cellStyleXfs`.
- **Tier:** V1
- **Depends on:** GRD-FMT-015

### GRD-FMT-017 — Theme colors and fonts (rendering)
- **User task:** See workbook colors and fonts as their author designed them.
- **Behavior:** A workbook has a theme made of a color scheme (12 slots: dark 1, light 1, dark 2, light 2, accents 1–6, hyperlink, followed hyperlink [UNVERIFIED against the ECMA-376 text]), a font scheme (major/heading and minor/body fonts per script) and an effect scheme. Formats may reference theme colors with a tint or shade, and theme fonts. These references are resolved when rendering. Color pickers show theme colors with lighter and darker variants plus standard colors.
- **UI location:** All color and font pickers.
- **Inputs/outputs:** Theme part.
- **Edge cases:** A file without a theme part uses the default theme defined by the product [Planner decision; see OQ list]. Tint math must match the reference to reproduce colors [UNVERIFIED algorithm details in ECMA-376].
- **OOXML mapping:** `xl/theme/theme1.xml` › `a:theme/a:themeElements` (`a:clrScheme`, `a:fontScheme`, `a:fmtScheme`); color references `color/@theme` and `@tint`.
- **Tier:** MVP
- **Depends on:** XCT-FNT-001

### GRD-FMT-018 — Change and customize the theme
- **User task:** Restyle the whole workbook at once.
- **Behavior:** The Themes gallery applies a built-in or saved theme. The Colors, Fonts and Effects galleries change parts of it. Customize Colors and Customize Fonts create named schemes. Save Current Theme writes a `.thmx` file to the data folder (SHL-PRT-001). Only theme-referencing formats change.
- **UI location:** Page Layout › Themes group.
- **Inputs/outputs:** Theme definitions.
- **Edge cases:** Built-in themes ship with the product. The set of included themes and fonts depends on font licensing (OQ list).
- **OOXML mapping:** `xl/theme/theme1.xml`; `.thmx` (theme package).
- **Tier:** V1
- **Depends on:** GRD-FMT-017

### GRD-FMT-019 — Gridlines and sheet display options
- **User task:** Show or hide gridlines and headings, or change gridline color.
- **Behavior:** Per-sheet toggles: Gridlines, Headings (row and column headers), Formula Bar (application-wide), and in Advanced settings zero values (show or hide) and gridline color. Printing gridlines and headings is a separate page-setup option (XCT-PRN-001).
- **UI location:** View › Show; Page Layout › Sheet Options; Settings › Grid › Display options for this worksheet.
- **Inputs/outputs:** Sheet view flags.
- **Edge cases:** Cells with a fill hide gridlines locally.
- **OOXML mapping:** `sheetView/@showGridLines`, `@showRowColHeaders`, `@showZeros`, `@defaultGridColor`/`@colorId`.
- **Tier:** MVP
- **Depends on:** none

## Conditional formatting

### GRD-FMT-020 — Conditional formatting rule engine
- **User task:** Format cells automatically according to their values.
- **Behavior:**
  - A rule has a type, parameters, a format (font style and color, border, fill, number format; size and font family cannot be changed [UNVERIFIED]) and an "applies to" range list.
  - Rules on a sheet are ordered. Higher rules take precedence, and new rules go to the top.
  - When rules conflict on the same attribute, the higher one wins. Non-conflicting formats from several true rules combine.
  - "Stop If True" stops evaluating lower rules for that cell. It cannot be set on data-bar, color-scale or icon-set rules.
  - Conditional formats override direct formatting for the attributes they set.
  - Rules are re-evaluated when values change.
- **UI location:** Home › Styles › Conditional Formatting.
- **Inputs/outputs:** Rule list per sheet → per-cell computed formats.
- **Edge cases:** Copy, paste, fill and Format Painter can fragment or duplicate rules. The product merges identical rules over adjacent ranges where possible [UNVERIFIED reference behavior]. Rules referencing other sheets are allowed in current versions [UNVERIFIED].
- **OOXML mapping:** `sheetN.xml` › `conditionalFormatting/@sqref` › `cfRule` (`@type`, `@priority`, `@stopIfTrue`, `@dxfId`, `formula`); `xl/styles.xml` › `dxfs/dxf`.
- **Tier:** MVP
- **Depends on:** GRD-FX-034, GRD-FMT-014

### GRD-FMT-021 — Highlight cells rules
- **User task:** Highlight values above a threshold, in a range, matching text, near today's date, or duplicated.
- **Behavior:** Presets: Greater Than, Less Than, Between, Equal To, Text that Contains, A Date Occurring (yesterday, today, tomorrow, last 7 days, last/this/next week or month) and Duplicate Values (duplicate or unique). Each has a value box and a format preset or custom format. The full dialog type is "Format only cells that contain": cell value comparisons, specific text (contains, does not contain, begins with, ends with), dates occurring, blanks, no blanks, errors, no errors.
- **UI location:** Home › Conditional Formatting › Highlight Cells Rules; New Rule dialog.
- **Inputs/outputs:** Comparison and values (constants or formulas).
- **Edge cases:** Date-occurring rules are volatile with respect to TODAY (GRD-FX-035). Text comparisons ignore case.
- **OOXML mapping:** `cfRule/@type` = `cellIs` (`@operator`), `containsText`/`notContainsText`/`beginsWith`/`endsWith` (`@text`), `timePeriod` (`@timePeriod`), `duplicateValues`/`uniqueValues`, `containsBlanks`/`containsErrors` and their negations.
- **Tier:** MVP
- **Depends on:** GRD-FMT-020

### GRD-FMT-022 — Top/bottom and average rules
- **User task:** Highlight the best or worst values, or those above or below average.
- **Behavior:** Top or Bottom N items or N percent, and Above or Below the average (optionally including equal values, or 1–3 standard deviations), evaluated over the applies-to range.
- **UI location:** Home › Conditional Formatting › Top/Bottom Rules; New Rule › "Format only top or bottom ranked values" / "Format only values that are above or below average".
- **Inputs/outputs:** N, percent flag, direction.
- **Edge cases:** Ties at the boundary are all included [UNVERIFIED].
- **OOXML mapping:** `cfRule/@type="top10"` (`@rank`, `@percent`, `@bottom`); `aboveAverage` (`@aboveAverage`, `@equalAverage`, `@stdDev`).
- **Tier:** V1
- **Depends on:** GRD-FMT-020

### GRD-FMT-023 — Data bars
- **User task:** See the magnitude of values as in-cell bars.
- **Behavior:** Each cell shows a bar proportional to its value between a minimum and a maximum. Each end can be automatic, lowest or highest value, number, percent, percentile or formula. Options: gradient or solid fill, border, bar direction, show bar only, negative-value color and axis position (automatic, midpoint, none).
- **UI location:** Home › Conditional Formatting › Data Bars; Edit Formatting Rule.
- **Inputs/outputs:** Bar settings.
- **Edge cases:** Negative bars and the axis are stored in the extension format. Older readers see only the basic bar.
- **OOXML mapping:** `cfRule[@type="dataBar"]/dataBar` (`cfvo`, `color`) plus `extLst/ext/x14:dataBar` for negative bars, axis and borders [UNVERIFIED element names].
- **Tier:** V1
- **Depends on:** GRD-FMT-020

### GRD-FMT-024 — Color scales
- **User task:** Shade cells along a color gradient by value.
- **Behavior:** Two-color or three-color scales between a minimum, an optional midpoint (default 50th percentile) and a maximum. Each point can be the lowest or highest value, number, percent, percentile or formula, with its own color. Cell colors are interpolated.
- **UI location:** Home › Conditional Formatting › Color Scales; Edit Formatting Rule.
- **Inputs/outputs:** Scale definition.
- **Edge cases:** Text cells are not shaded. If every value is equal, cells take the minimum color [UNVERIFIED].
- **OOXML mapping:** `cfRule[@type="colorScale"]/colorScale` (`cfvo` ×2 or ×3, `color` ×2 or ×3).
- **Tier:** V1
- **Depends on:** GRD-FMT-020

### GRD-FMT-025 — Icon sets
- **User task:** Classify values into 3, 4 or 5 categories with icons.
- **Behavior:** Built-in icon sets (arrows, traffic lights, flags, ratings and others) with thresholds per icon (number, percent, percentile, formula; > or ≥). Options: reverse icon order, show icon only, and per-category "No Cell Icon".
- **UI location:** Home › Conditional Formatting › Icon Sets; Edit Formatting Rule.
- **Inputs/outputs:** Icon-set settings.
- **Edge cases:** Custom (mixed) icon sets are stored in the extension format. Icon artwork must be original to the product (IP rule) while keeping the same semantic set identifiers.
- **OOXML mapping:** `cfRule[@type="iconSet"]/iconSet` (`@iconSet`, `@reverse`, `@showValue`, `cfvo`); custom sets in `x14:iconSet` [UNVERIFIED].
- **Tier:** V1
- **Depends on:** GRD-FMT-020

### GRD-FMT-026 — Formula-based rules
- **User task:** Highlight cells by any condition, for example whole rows where a status column says "Late".
- **Behavior:** "Use a formula to determine which cells to format" evaluates a logical formula for each cell. References are relative to the top-left cell of the applies-to range. The format applies where the formula returns TRUE or a non-zero number.
- **UI location:** New Rule › Use a formula…
- **Inputs/outputs:** Formula (invariant form stored).
- **Edge cases:** A formula returning an error is treated as FALSE [UNVERIFIED]. Mixed and absolute references enable row-wise highlighting.
- **OOXML mapping:** `cfRule/@type="expression"` with `formula`.
- **Tier:** MVP
- **Depends on:** GRD-FMT-020, GRD-FX-010

### GRD-FMT-027 — Conditional Formatting Rules Manager
- **User task:** Review, edit and reorder all rules.
- **Behavior:** The dialog lists rules for the current selection, the sheet, or a table or pivot. Columns show rule (description), format preview, applies to (editable reference) and Stop If True. Buttons are New Rule, Edit Rule, Delete Rule, Duplicate Rule, Move Up and Move Down. Changes apply on OK or Apply. The wireframe is in `10_ui-layout.md`.
- **UI location:** Home › Conditional Formatting › Manage Rules.
- **Inputs/outputs:** Rule list.
- **Edge cases:** Editing "applies to" to an invalid reference is rejected.
- **OOXML mapping:** `conditionalFormatting`/`cfRule` priorities rewritten.
- **Tier:** MVP
- **Depends on:** GRD-FMT-020

### GRD-FMT-028 — Clear conditional formatting
- **User task:** Remove rules.
- **Behavior:** Clear Rules from Selected Cells, Entire Sheet, This Table or This PivotTable.
- **UI location:** Home › Conditional Formatting › Clear Rules.
- **Inputs/outputs:** Rule removal.
- **Edge cases:** Clearing from a selection trims the applies-to ranges of rules that cover it.
- **OOXML mapping:** Removal of `cfRule` elements.
- **Tier:** MVP
- **Depends on:** GRD-FMT-020

### GRD-FMT-029 — Sheet background picture
- **User task:** Put an image behind the sheet for on-screen display.
- **Behavior:** Page Layout › Background tiles an image behind the cells. It is not printed.
- **UI location:** Page Layout › Page Setup › Background / Delete Background.
- **Inputs/outputs:** Image from a local file (no online image sources).
- **Edge cases:** Large images are stored once per sheet.
- **OOXML mapping:** `sheetN.xml` › `picture/@r:id` → image part.
- **Tier:** V2
- **Depends on:** GRD-FMT-019

## Sources
- https://support.microsoft.com/en-us/help/922069/information-about-the-settings-in-the-format-cells-dialog-box-in-excel
- https://support.microsoft.com/en-us/excel/wrap-text-in-a-cell-in-excel
- https://support.microsoft.com/en-us/excel/get-started/merge-and-unmerge-cells-in-excel
- https://support.microsoft.com/en-us/office/change-the-column-width-and-row-height-72f5e3cc-994d-43e8-ae58-9774a0905f46
- https://support.microsoft.com/en-us/excel/get-started/hide-or-show-rows-or-columns
- https://support.microsoft.com/en-us/excel/apply-or-remove-cell-borders-on-a-worksheet
- https://support.microsoft.com/en-us/excel/apply-or-remove-cell-shading-in-excel
- https://support.microsoft.com/en-us/office/copy-cell-formatting-b9fe82ea-c0a0-41de-837b-d2f15dd41ea9
- https://support.microsoft.com/en-us/excel/apply-create-or-remove-a-cell-style
- https://support.microsoft.com/en-us/excel/change-the-appearance-of-your-worksheet
- https://support.microsoft.com/en-us/excel/use-conditional-formatting-to-highlight-information-in-excel
- https://support.microsoft.com/en-us/excel/use-data-bars-color-scales-and-icon-sets-to-highlight-data
- https://support.microsoft.com/en-us/office/excel-specifications-and-limits-1672b34d-7043-467e-8e27-269d656771c3
- https://support.microsoft.com/en-us/accessibility/excel/keyboard-shortcuts-in-excel
- https://ecma-international.org/publications-and-standards/standards/ecma-376/
