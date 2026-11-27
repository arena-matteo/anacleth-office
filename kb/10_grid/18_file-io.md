---
id: GRD-IO
title: Grid file input/output, page setup and print layout
app: grid
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/10_grid/13_formula-engine.md, kb/40_cross-cutting.md, kb/02_launcher-and-shell.md, kb/90_handoff/open-questions.md]
sources_count: 21
---

# Grid file input/output, page setup and print layout

Native format: OOXML SpreadsheetML (`.xlsx`). Secondary format: ODF spreadsheet (`.ods`). Plain-text exchange: `.csv` and `.txt`. PDF is an export only (XCT-PDF-001). The guiding rule is **round-trip preservation**: content the product does not understand is kept and written back unchanged (`kb/01_scope-glossary.md` §3.1).

**Planner note:** OOXML packages are ZIP files of XML parts plus relationships, defined in ECMA-376 Parts 1–4. Excel files also use Microsoft-specific extensions documented in [MS-XLSX] (for example `x14`/`x15` `extLst` content and future functions). Supporting the 1,048,576 × 16,384 grid needs streaming parsing and sparse storage. Encryption uses the separate [MS-OFFCRYPTO] container format [UNVERIFIED reference name]. Whether to adopt a library for each of these, or build in-house, is an open question.

## Formats and preservation

### GRD-IO-001 — Open .xlsx workbooks
- **User task:** Open spreadsheets received from others.
- **Behavior:** Reads the package: content types, relationships, workbook, sheets, shared strings, styles, theme, defined names, tables, comments, drawings, charts, pivot parts, external links and properties. Values, formulas (with cached results) and formats load into the cell model. Both transitional and strict conformance are accepted [UNVERIFIED that strict conformance is common in practice]. Unknown parts and unknown extension elements are retained in memory for saving (GRD-IO-003).
- **UI location:** File › Open (SHL-LCH-003).
- **Inputs/outputs:** `.xlsx` → workbook.
- **Edge cases:** Malformed packages trigger repair (GRD-IO-015). A file with no cached values is calculated on load (GRD-FX-047). Shared formulas are expanded (GRD-FX-010). Very large files report progress, and opening can be cancelled.
- **OOXML mapping:** `[Content_Types].xml`, `_rels/.rels`, `xl/workbook.xml`, `xl/_rels/workbook.xml.rels`, `xl/worksheets/sheetN.xml`, `xl/sharedStrings.xml`, `xl/styles.xml`, `xl/theme/theme1.xml`, `docProps/core.xml`, `docProps/app.xml`.
- **Tier:** MVP
- **Depends on:** SHL-LCH-003

### GRD-IO-002 — Save .xlsx workbooks
- **User task:** Save work in the standard format.
- **Behavior:** Writes a valid transitional OOXML package:
  - Cached values for every formula, written invariantly (XCT-LOC-005).
  - A deduplicated style table (GRD-FMT note) and shared strings.
  - `calcPr` reflecting the calculation settings.
  - Future functions with the `_xlfn.` prefix (GRD-FX-041).
  Save uses safe save (XCT-ASV-005) and updates document properties (GRD-IO-016).
- **UI location:** File › Save (Ctrl+S), Save As (F12).
- **Inputs/outputs:** Workbook → `.xlsx`.
- **Edge cases:** Saving over a file opened read-only redirects to Save As. Untitled workbooks always go through Save As. File names may be at most 218 characters including the path (reference limit).
- **OOXML mapping:** As GRD-IO-001; `xl/calcChain.xml` is optional and may be omitted.
- **Tier:** MVP
- **Depends on:** GRD-IO-001, XCT-ASV-005

### GRD-IO-003 — Preservation of unsupported content
- **User task:** Edit a sophisticated workbook without destroying the features the product lacks.
- **Behavior:** Parts, elements and attributes that are not interpreted are kept and written back unchanged, with their relationships. This covers unknown `extLst` extensions, `mc:AlternateContent` blocks, custom XML, slicers, data model, connections, and unsupported chart types. When the user edits cells that such content depends on (for example a slicer's table), the product keeps the content and warns that it may be stale [product decision; see OQ list].
- **UI location:** Info bar on open: "This workbook contains features that Grid preserves but cannot edit" (list on demand).
- **Inputs/outputs:** Opaque parts.
- **Edge cases:** Deleting a sheet removes that sheet's opaque parts, and relationships to them are cleaned. Package digital signatures become invalid after any save, and the user is warned.
- **OOXML mapping:** Any part; `mc:Ignorable`, `mc:AlternateContent` (ECMA-376 Part 3, Markup Compatibility).
- **Tier:** MVP
- **Depends on:** GRD-IO-001

### GRD-IO-004 — Macro-enabled workbooks (.xlsm, .xltm)
- **User task:** Open a workbook that contains macros.
- **Behavior:** The workbook opens with its data, formulas and formats. Macros are never run, and an info bar says that the macros are disabled and cannot run in this product. Saving as `.xlsm` writes the VBA project part back byte for byte. Saving as `.xlsx` drops it after a warning. Whether to preserve or drop macro parts by default is an open question.
- **UI location:** Info bar; Save As type list.
- **Inputs/outputs:** `xl/vbaProject.bin` as an opaque part.
- **Edge cases:** Form controls and ActiveX controls are preserved as opaque content and shown as static pictures, or not at all [UNVERIFIED rendering availability].
- **OOXML mapping:** `xl/vbaProject.bin`; content type `application/vnd.ms-excel.sheet.macroEnabled.main+xml`.
- **Tier:** MVP
- **Depends on:** GRD-IO-003

### GRD-IO-005 — Workbook templates (.xltx)
- **User task:** Start new workbooks from a template, or save one.
- **Behavior:** Opening a `.xltx` creates an untitled copy (SHL-LCH-007). "Save As › Template" writes `.xltx` with the template content type.
- **UI location:** File › Save As › type "Grid Template (.xltx)".
- **Inputs/outputs:** Template package.
- **Edge cases:** Opening a template for editing (to change the template itself) uses File › Open with "Open as template file" [UNVERIFIED reference mechanism].
- **OOXML mapping:** Content type `application/vnd.openxmlformats-officedocument.spreadsheetml.template.main+xml`.
- **Tier:** V1
- **Depends on:** GRD-IO-002, SHL-LCH-007

### GRD-IO-006 — Open CSV files
- **User task:** Open comma-separated data.
- **Behavior:** Opening a `.csv` reads it into one sheet named after the file.
  - Encoding: UTF-8 when a BOM is present or the bytes validate as UTF-8, otherwise the system code page [UNVERIFIED reference heuristic; product decision, see OQ list].
  - Delimiter: the locale list separator (comma, or semicolon in comma-decimal locales).
  - Quoted fields may contain delimiters, doubled quotes and line breaks.
  - Each field is typed with the input parser (GRD-CEL-003), so long numbers lose precision and leading zeros are dropped, as in the reference.
- **UI location:** File › Open (type .csv); drag and drop.
- **Inputs/outputs:** Text → one sheet.
- **Edge cases:** More than 1,048,576 rows are truncated with a warning. Ragged rows are allowed. When the result is saved back to CSV, only that sheet's values are written.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-CEL-003, XCT-LOC-001

### GRD-IO-007 — Text Import Wizard
- **User task:** Control how a text file is split and typed.
- **Behavior:** A three-step wizard, also used for `.txt` files and on demand for `.csv`:
  1. Data type (Delimited or Fixed width), file origin (encoding), start import at row, "my data has headers".
  2. Delimiters (tab, semicolon, comma, space, other), "treat consecutive delimiters as one", text qualifier — or fixed-width break lines.
  3. Per-column format (General, Text, Date with order, Do not import). Advanced: the decimal and thousands separators used in the file, and trailing minus signs.
- **UI location:** File › Open (.txt); Data › Get Data › From Text (local file only).
- **Inputs/outputs:** Parsing specification.
- **Edge cases:** A preview shows the first rows. Choosing Text for an ID column keeps leading zeros.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** GRD-IO-006

### GRD-IO-008 — Save as CSV and text
- **User task:** Export data for other programs.
- **Behavior:** Save As CSV (comma-delimited, or the locale list separator), CSV UTF-8, Text (tab-delimited) and Unicode Text.
  - Only the active sheet is saved, and the user is warned when the workbook has several sheets.
  - Values are written as displayed in their number format [UNVERIFIED for all formats].
  - Formulas, formatting and objects are lost, with a warning.
  - Fields containing the delimiter, quotes or line breaks are quoted.
- **UI location:** File › Save As › type list; File › Export › Change File Type.
- **Inputs/outputs:** Sheet → text.
- **Edge cases:** After saving to CSV the document is still open as CSV, and a later Save warns again [UNVERIFIED reference flow]. The line ending is CRLF [UNVERIFIED; product decision].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-IO-006

### GRD-IO-009 — Open and save OpenDocument spreadsheets (.ods)
- **User task:** Exchange files with ODF-based applications.
- **Behavior:** Reads and writes ODF 1.2/1.3 spreadsheet documents: tables, cell values, formulas (translated to and from OpenFormula, GRD-IO-010), styles, merged cells, column widths and row heights, defined names, print ranges, comments, basic charts and images. Features without ODF equivalents are dropped on save, after a warning that lists them. The reference documents losses for pivot table styles and calculated fields, chart data tables, some data labels, trendlines and error bars, WordArt (converted to plain text boxes), table styles, password-protected sheets (cannot be saved), and comment formatting.
- **UI location:** File › Open / Save As (.ods).
- **Inputs/outputs:** ODF package (`content.xml`, `styles.xml`, `meta.xml`, `settings.xml`, `manifest.xml`).
- **Edge cases:** Functions without an OpenFormula equivalent are written in an application-specific namespace or left untranslatable, which must be decided (OQ list). ODF dates and booleans use typed attributes.
- **OOXML mapping:** none (ODF: `office:spreadsheet`, `table:table`, `table:table-cell` with `office:value-type`, `table:formula`).
- **Tier:** V1
- **Depends on:** GRD-IO-010

### GRD-IO-010 — Formula translation between OOXML and OpenFormula
- **User task:** Keep formulas working across file formats.
- **Behavior:** Converts between the invariant Excel grammar and OpenFormula:
  - Separators: `;` between arguments in OpenFormula.
  - References: `[.A1]` and `[Sheet1.A1:.B2]` in OpenFormula.
  - The `of:` namespace prefix.
  - Function names: by name, using the OpenFormula mappings recorded per function in `kb/10_grid/14_functions/*` (for example legacy names map to LEGACY.*).
  - Error literals.
- **UI location:** none
- **Inputs/outputs:** Formula text ↔ formula text.
- **Edge cases:** Structured references, spill references and LAMBDA have no OpenFormula form [UNVERIFIED for ODF 1.3]. Such formulas are written with their cached values and flagged in the loss warning.
- **OOXML mapping:** `c/f` ↔ ODF `table:formula`.
- **Tier:** V1
- **Depends on:** GRD-FX-001

### GRD-IO-011 — Legacy and other spreadsheet formats
- **User task:** Open very old or unusual spreadsheet files.
- **Behavior:**
  - Excel 97–2003 `.xls` (BIFF8) and `.xlsb` (binary) can be opened and converted, and are saved as `.xlsx` (no writing of BIFF). V2.
  - XML Spreadsheet 2003, SYLK, DIF, DBF, `.prn`, Works `.xlr`, `.xlw` and `.xlam`/`.xla` add-ins are not supported (OUT: low value, or executable add-ins).
- **UI location:** File › Open type list.
- **Inputs/outputs:** Binary → workbook.
- **Edge cases:** BIFF password encryption (RC4) [UNVERIFIED] is not supported.
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** GRD-IO-002

### GRD-IO-012 — Encrypted workbooks (password to open)
- **User task:** Protect a file with a password, or open a protected file.
- **Behavior:** Opening an encrypted file prompts for the password. Passwords are case-sensitive, with no reference restrictions on length or characters. "Encrypt with Password" sets a password to open, and saving then writes the encrypted container. Forgotten passwords cannot be recovered.
- **UI location:** File › Info › Protect Workbook › Encrypt with Password.
- **Inputs/outputs:** Encrypted container.
- **Edge cases:** A wrong password is rejected without revealing details. The password strength rule is the user's responsibility.
- **OOXML mapping:** Encrypted OLE compound file wrapping the package (`EncryptionInfo`, `EncryptedPackage` streams) [UNVERIFIED stream names; see Planner note].
- **Tier:** V1
- **Depends on:** GRD-IO-002

### GRD-IO-013 — Password to modify and read-only recommended
- **User task:** Let others read a file, but not change it without a password.
- **Behavior:** Save As › Tools › General Options sets a password to modify and "Read-only recommended". On open, the user is asked for the modify password or can open read-only. Read-only recommended only prompts and does not prevent changes.
- **UI location:** Save As dialog › Tools › General Options [UNVERIFIED Windows path; documented for macOS under File › Passwords].
- **Inputs/outputs:** Write-reservation settings.
- **Edge cases:** This is not encryption.
- **OOXML mapping:** `xl/workbook.xml` › `fileSharing` (`@readOnlyRecommended`, `@userName`, password hash attributes).
- **Tier:** V2
- **Depends on:** GRD-IO-002

### GRD-IO-014 — Compatibility and feature-loss warnings
- **User task:** Know what will be lost before saving to another format.
- **Behavior:** Before saving to `.ods`, `.csv` or `.txt`, a checker lists features that will be lost or degraded, with counts and "Find" links. The user can continue or cancel.
- **UI location:** Save flow dialog; File › Info › Check for Issues › Check Compatibility.
- **Inputs/outputs:** Issue list.
- **Edge cases:** The dialog can be suppressed per document.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** GRD-IO-009

### GRD-IO-015 — Open and repair
- **User task:** Recover data from a damaged file.
- **Behavior:** When a package fails to parse, the product offers to repair it: skip damaged parts, rebuild missing relationships, and keep cell values even if formulas or formats are lost. A report lists what was removed. "Extract data" mode recovers values only.
- **UI location:** Automatic on open errors; File › Open › Open and Repair.
- **Inputs/outputs:** Repaired workbook (untitled copy).
- **Edge cases:** The original file is never modified.
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** GRD-IO-001

### GRD-IO-016 — Document properties
- **User task:** See and set title, author, subject and other metadata.
- **Behavior:** File › Info shows core properties (title, subject, author, keywords, comments, created, modified, last modified by), application properties and custom properties. Author and last-modified-by come from SHL-SET-002. Unknown properties are preserved.
- **UI location:** File › Info › Properties.
- **Inputs/outputs:** Property sets.
- **Edge cases:** "Remove personal information" (Document Inspector) is V2.
- **OOXML mapping:** `docProps/core.xml` (Dublin Core), `docProps/app.xml`, `docProps/custom.xml`.
- **Tier:** MVP
- **Depends on:** SHL-SET-002

## Page setup and print layout

### GRD-PGS-001 — Page setup: orientation, paper, margins, centering
- **User task:** Prepare a sheet for printing.
- **Behavior:** Per-sheet settings: orientation (portrait or landscape), paper size (from the printer or a standard list), margins (top, bottom, left, right, header, footer; presets Normal, Wide, Narrow and custom), center on page (horizontally and/or vertically), first page number (Auto or a value) and print quality.
- **UI location:** Page Layout › Page Setup group; Page Setup dialog (Page, Margins, Header/Footer, Sheet tabs); File › Print settings.
- **Inputs/outputs:** Page setup.
- **Edge cases:** Paper sizes the current printer does not offer are kept as stored [UNVERIFIED].
- **OOXML mapping:** `sheetN.xml` › `pageMargins` (`@left`, `@right`, `@top`, `@bottom`, `@header`, `@footer`), `pageSetup` (`@orientation`, `@paperSize`, `@firstPageNumber`, `@useFirstPageNumber`), `printOptions` (`@horizontalCentered`, `@verticalCentered`).
- **Tier:** MVP
- **Depends on:** XCT-PRN-001

### GRD-PGS-002 — Print area
- **User task:** Print only part of a sheet.
- **Behavior:** Set Print Area defines the range(s) to print; several areas print on separate pages. Add to Print Area extends it. Clear Print Area removes all areas.
- **UI location:** Page Layout › Page Setup › Print Area.
- **Inputs/outputs:** Defined name `_xlnm.Print_Area` (sheet-scoped).
- **Edge cases:** "Ignore print area" can be chosen at print time.
- **OOXML mapping:** `definedName[@name="_xlnm.Print_Area"][@localSheetId]`.
- **Tier:** MVP
- **Depends on:** GRD-FX-014

### GRD-PGS-003 — Print titles
- **User task:** Repeat header rows or columns on every printed page.
- **Behavior:** "Rows to repeat at top" (for example `$1:$1`) and "Columns to repeat at left" are chosen by typing or by selecting in the sheet. They affect printing only.
- **UI location:** Page Layout › Page Setup › Print Titles (Page Setup › Sheet tab).
- **Inputs/outputs:** Defined name `_xlnm.Print_Titles`.
- **Edge cases:** Unavailable when several sheets are selected.
- **OOXML mapping:** `definedName[@name="_xlnm.Print_Titles"]`.
- **Tier:** V1
- **Depends on:** GRD-PGS-001

### GRD-PGS-004 — Scaling to fit
- **User task:** Fit a sheet onto a set number of pages.
- **Behavior:** Either "Adjust to N% normal size", or "Fit to W page(s) wide by T tall" (either box can be left empty for automatic). Ribbon shortcuts: Width, Height, Scale. Fit-to ignores manual page breaks.
- **UI location:** Page Layout › Scale to Fit; Page Setup › Page › Scaling; Print view › scaling drop-down (Fit Sheet on One Page, Fit All Columns on One Page, Fit All Rows on One Page).
- **Inputs/outputs:** Scale settings.
- **Edge cases:** Text can become unreadably small. The reference scale range is 10%–400% [UNVERIFIED for print scaling].
- **OOXML mapping:** `pageSetup/@scale`, `@fitToWidth`, `@fitToHeight`; `sheetPr/pageSetUpPr/@fitToPage`.
- **Tier:** MVP
- **Depends on:** GRD-PGS-001

### GRD-PGS-005 — Headers and footers
- **User task:** Print page numbers, dates, file names or titles on every page.
- **Behavior:**
  - Left, center and right sections for the header and the footer, chosen from presets or edited with inserted elements: page number, number of pages, current date, current time, file path, file name, sheet name and picture.
  - Options: Different First Page, Different Odd & Even Pages, Scale with Document, Align with Page Margins.
  - Editing happens in Page Layout view (GRD-PGS-007) or in the Page Setup dialog.
- **UI location:** Insert › Text › Header & Footer; Page Setup › Header/Footer tab.
- **Inputs/outputs:** Header/footer strings with field codes.
- **Edge cases:** A page number offset (for example "&[Page]+2") adjusts the numbering. A header or footer string is at most 255 characters (reference limit).
- **OOXML mapping:** `sheetN.xml` › `headerFooter` (`@differentFirst`, `@differentOddEven`, `@scaleWithDoc`, `@alignWithMargins`; `oddHeader`, `oddFooter`, `evenHeader`, `firstHeader`…) with section codes `&L &C &R` and field codes `&P &N &D &T &Z &F &A` [UNVERIFIED code letters].
- **Tier:** V1
- **Depends on:** GRD-PGS-001

### GRD-PGS-006 — Page breaks and Page Break Preview
- **User task:** Control where pages split.
- **Behavior:** Insert Page Break (above and/or left of the active cell), Remove Page Break, and Reset All Page Breaks. In Page Break Preview view, automatic breaks show as dashed lines and manual breaks as solid lines, and both can be dragged; moving an automatic break makes it manual.
- **UI location:** Page Layout › Page Setup › Breaks; View › Workbook Views › Page Break Preview.
- **Inputs/outputs:** Manual breaks.
- **Edge cases:** At most 1,026 horizontal and vertical page breaks (reference limit).
- **OOXML mapping:** `rowBreaks/brk`, `colBreaks/brk` (`@id`, `@man`); `sheetView/@view="pageBreakPreview"`.
- **Tier:** V1
- **Depends on:** GRD-PGS-001

### GRD-PGS-007 — Page Layout view
- **User task:** Edit the sheet while seeing printed pages, headers and margins.
- **Behavior:** A view that shows the sheet as pages with rulers, editable header and footer areas, and margins. Cells remain editable.
- **UI location:** View › Workbook Views › Page Layout; status bar view buttons.
- **Inputs/outputs:** View mode (saved).
- **Edge cases:** Frozen panes are not shown in this view [UNVERIFIED].
- **OOXML mapping:** `sheetView/@view="pageLayout"`.
- **Tier:** V2
- **Depends on:** GRD-PGS-005

### GRD-PGS-008 — Sheet print options
- **User task:** Choose what extra items appear on paper.
- **Behavior:** Gridlines (not printed by default), Row and column headings, Black and white, Draft quality, Comments and notes (none, at end of sheet, as displayed), Cell errors as (displayed, blank, "--", #N/A) and Page order (down then over, or over then down).
- **UI location:** Page Setup › Sheet tab; Page Layout › Sheet Options › Print.
- **Inputs/outputs:** Print flags.
- **Edge cases:** none
- **OOXML mapping:** `printOptions` (`@gridLines`, `@headings`); `pageSetup` (`@blackAndWhite`, `@draft`, `@cellComments`, `@errors`, `@pageOrder`).
- **Tier:** V1
- **Depends on:** GRD-PGS-001

### GRD-PGS-009 — Print and export scope for workbooks
- **User task:** Print or export to PDF the right sheets.
- **Behavior:** The Grid print view offers Print Active Sheets (default), Print Entire Workbook, Print Selection, and "Ignore Print Area". The same scopes apply to PDF export (XCT-PDF-002). Pages are generated from page setup, print areas, titles, breaks and scaling.
- **UI location:** File › Print (XCT-PRN-001).
- **Inputs/outputs:** Pages.
- **Edge cases:** Empty sheets produce no pages. Hidden rows and columns are not printed.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-PRN-001, GRD-PGS-001

## Sources
- https://support.microsoft.com/en-us/excel/file-formats-that-are-supported-in-excel
- https://support.microsoft.com/en-us/office/save-a-workbook-in-another-file-format-6a16c862-4a36-48f9-a300-c2ca0065286e
- https://support.microsoft.com/en-us/office/differences-between-the-opendocument-spreadsheet-ods-format-and-the-excel-for-windows-xlsx-format-3db958c8-e0ac-49a5-9965-2c2f8afbd960
- https://support.microsoft.com/en-us/excel/get-started/import-or-export-text-txt-or-csv-files
- https://support.microsoft.com/en-us/excel/text-import-wizard
- https://support.microsoft.com/en-us/office/require-a-password-to-open-or-modify-a-workbook-10579f0e-b2d9-4c05-b9f8-4109a6bce643
- https://support.microsoft.com/en-us/excel/get-started/protect-an-excel-file
- https://support.microsoft.com/en-us/excel/repairing-a-corrupted-workbook
- https://support.microsoft.com/en-us/excel/page-setup
- https://support.microsoft.com/en-us/excel/repeat-specific-rows-or-columns-on-every-printed-page
- https://support.microsoft.com/en-us/excel/scale-a-worksheet
- https://support.microsoft.com/en-us/office/headers-and-footers-in-a-worksheet-cae2a88c-64a7-42ab-96a4-28d2fc16ad31
- https://support.microsoft.com/en-us/excel/set-or-clear-a-print-area-on-a-worksheet
- https://support.microsoft.com/en-us/excel/insert-move-or-delete-page-breaks-in-a-worksheet
- https://support.microsoft.com/en-us/excel/get-started/print-a-worksheet-or-workbook
- https://support.microsoft.com/en-us/office/excel-specifications-and-limits-1672b34d-7043-467e-8e27-269d656771c3
- https://ecma-international.org/publications-and-standards/standards/ecma-376/
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/3d025add-118d-4413-9856-ab65712ec1b0
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://help.libreoffice.org/latest/en-US/text/shared/optionen/01060900.html
