---
id: XCT
title: Cross-cutting services (undo, clipboard, print, PDF, recovery, locale, accessibility, fonts, proofing, find, logging)
app: cross-cutting
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/01_scope-glossary.md, kb/02_launcher-and-shell.md, kb/10_grid/13_formula-engine.md, kb/90_handoff/open-questions.md]
sources_count: 15
---

# Cross-cutting services

These services behave the same in Grid, Page and Deck. Editor files refer to them by ID and only describe editor-specific differences.

## Undo and redo

### XCT-UND-001 — Multi-level undo and redo
- **User task:** Reverse mistakes step by step, and re-apply what was undone.
- **Behavior:** Each editor keeps one undo stack per document. Every user edit that changes document content or formatting pushes one entry, and a compound command such as Paste Special or Sort pushes a single entry. Undo reverts the latest entry and moves it to the redo stack. Redo re-applies it. Any new edit clears the redo stack. The stack holds at least 100 entries, the reference default, and the oldest entries are dropped first. Saving does not clear the stack, so edits can be undone after a save and the document saved again.
- **UI location:** Quick Access Toolbar › Undo / Redo; Ctrl+Z (undo), Ctrl+Y (redo); macOS: Cmd+Z, Cmd+Y [UNVERIFIED for macOS redo binding; Shift+Cmd+Z is also common, see GRD-KEY/PAG-KEY/DCK-KEY entries].
- **Inputs/outputs:** Undo entries are an in-memory history and are never saved to the file.
- **Edge cases:** File-tab commands (save, print, export) are not undoable, matching the reference. Selection changes and scrolling are not undo entries. A failed operation leaves no entry. Undo across documents does not exist, since each document is independent. Recalculation results are not entries; they follow the restored inputs (GRD-FX entries).
- **OOXML mapping:** none (application state)
- **Tier:** MVP
- **Depends on:** none

### XCT-UND-002 — Undo/redo history list
- **User task:** Undo several steps at once by picking from a list.
- **Behavior:** The Undo and Redo buttons have a drop-down that lists the stack entries with short descriptions ("Typing 'abc' in B2", "Paste", "Bold"). Picking entry n undoes the n most recent entries as one operation.
- **UI location:** Quick Access Toolbar › Undo drop-down arrow.
- **Inputs/outputs:** Entry labels.
- **Edge cases:** The list is capped at the stack size.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** XCT-UND-001

### XCT-UND-003 — Repeat last action
- **User task:** Apply the same action again to another selection, such as the same formatting.
- **Behavior:** When the redo stack is empty, Redo (Ctrl+Y or F4) repeats the last repeatable action on the current selection. Actions that cannot be repeated (for example entering a formula in Grid) show the command as unavailable ("Can't Repeat").
- **UI location:** Ctrl+Y / F4; optional Repeat button on the Quick Access Toolbar.
- **Inputs/outputs:** Last action and current selection.
- **Edge cases:** Repeat targets the current selection, not the original one.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** XCT-UND-001

## Clipboard

### XCT-CLP-001 — Cut, copy and paste within an editor
- **User task:** Move or duplicate content.
- **Behavior:** Copy puts the selection on the system clipboard in an internal rich format plus the common interchange formats (XCT-CLP-002). Cut does the same and marks the source for removal. Grid removes the source only when the paste happens; Page and Deck remove it at once (GRD-CEL entries describe the Grid marquee behavior). Paste inserts at the caret or selection, keeping source formatting by default.
- **UI location:** Home › Clipboard › Cut / Copy / Paste; context menu; Ctrl+X / Ctrl+C / Ctrl+V (Cmd on macOS).
- **Inputs/outputs:** Clipboard payload.
- **Edge cases:** Pasting into a protected or read-only region is refused with a message. Very large payloads (for example a full-sheet copy) must not freeze the UI; the Planner sets a responsiveness budget.
- **OOXML mapping:** none (clipboard formats only)
- **Tier:** MVP
- **Depends on:** XCT-UND-001

### XCT-CLP-002 — Interchange with other applications
- **User task:** Copy between this product and other programs (browsers, text editors, other office suites).
- **Behavior:** On copy, the product offers plain text (Grid: tab-separated rows, newline-terminated), HTML, and an image when the selection is a picture or chart. On paste, it prefers its own format, then HTML, then plain text, then image. Plain text pasted into Grid is split at tabs and newlines into cells.
- **UI location:** Same as XCT-CLP-001.
- **Inputs/outputs:** OS clipboard formats.
- **Edge cases:** Text that looks like a number or date is parsed with the active locale (XCT-LOC-001). HTML is sanitized: scripts and remote resources are dropped, and no network fetch happens for remote image URLs (offline rule).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-CLP-001, XCT-LOC-001

### XCT-CLP-003 — Cross-editor paste (Grid → Page/Deck and back)
- **User task:** Put a range of cells into a document or slide as a table, or put a Page table into a sheet.
- **Behavior:** A Grid range pasted into Page or Deck becomes a native table with cell text and basic formatting (font, fill, borders, alignment). Values are pasted as displayed, with no live link. A Page or Deck table pasted into Grid fills one cell per table cell. A Grid chart pasted into Page or Deck becomes an embedded chart with its own copied data. Whether it can still be edited depends on GRD-CHT, PAG-IMG and DCK-TBC entries.
- **UI location:** Paste; Paste Special (XCT-CLP-004).
- **Inputs/outputs:** Internal rich clipboard format.
- **Edge cases:** Merged Grid cells become merged table cells. Formulas paste as their values. Ranges larger than a configured limit ask for confirmation [limit value: see OQ list].
- **OOXML mapping:** Target editor's table elements (`w:tbl`, `a:tbl`) and chart parts.
- **Tier:** V1
- **Depends on:** XCT-CLP-002

### XCT-CLP-004 — Paste options (keep formatting / text only)
- **User task:** Choose how pasted content is formatted.
- **Behavior:** After a paste, a small Paste Options button appears next to the pasted content. It offers Keep Source Formatting, Match Destination Formatting / Merge Formatting, and Keep Text Only. Grid's richer Paste Special dialog is GRD-CEL-specific. Ctrl+Shift+V pastes as plain text in Page and Deck [UNVERIFIED as reference default in all versions].
- **UI location:** Paste Options button; Home › Clipboard › Paste drop-down.
- **Inputs/outputs:** Choice of paste mode.
- **Edge cases:** The button goes away on the next edit.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-CLP-001

### XCT-CLP-005 — Multi-item clipboard pane
- **User task:** Collect several items and paste them later in any order.
- **Behavior:** An optional Clipboard pane keeps up to 24 recent copied items (text snippets or thumbnails), newest on top, as in the reference. When a 25th item arrives, the oldest is dropped. Paste All and Clear All are available. The pane exists only while the program runs.
- **UI location:** Home › Clipboard › dialog launcher (pane).
- **Inputs/outputs:** In-memory item list.
- **Edge cases:** Items copied from other programs are collected only while the pane is open, or when the "collect without showing" option is on.
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** XCT-CLP-002

### XCT-CLP-006 — Paste images
- **User task:** Paste a screenshot or picture.
- **Behavior:** An image on the clipboard is inserted as a picture object: a floating picture in Grid and Deck, inline at the caret in Page. It keeps its original pixel data, and the display size is fitted to the target when larger.
- **UI location:** Paste.
- **Inputs/outputs:** PNG/bitmap clipboard data.
- **Edge cases:** Unsupported image formats are refused with a message.
- **OOXML mapping:** Image stored as a media part (`xl/media/`, `word/media/`, `ppt/media/`) referenced from drawing XML.
- **Tier:** MVP
- **Depends on:** XCT-CLP-002

## Print

### XCT-PRN-001 — Print view with preview
- **User task:** Check how the document will look on paper and print it.
- **Behavior:** File › Print opens a full-window print view. The left side holds settings: printer, copies, page range, sides, collation, orientation, paper size, margins and scaling. Each editor adds its own settings (Grid: active sheets / entire workbook / selection and fit-to options; Deck: slides per page and notes / handouts). The right side shows a live page preview with page navigation and zoom. Print sends the job to the OS print system.
- **UI location:** File › Print; Ctrl+P.
- **Inputs/outputs:** Document and page setup → print job.
- **Edge cases:** No printers installed → the preview still works, and Print is disabled with a hint to export a PDF (XCT-PDF-001). Changing a setting re-paginates the preview.
- **OOXML mapping:** Page setup is stored per editor: `xl/worksheets/sheetN.xml` › `pageSetup`/`pageMargins`; `word/document.xml` › `w:sectPr`; `ppt/presentation.xml` › `p:notesSz`.
- **Tier:** MVP
- **Depends on:** XCT-FNT-001

### XCT-PRN-002 — Printer selection and properties
- **User task:** Choose a printer and its driver options.
- **Behavior:** Lists the installed OS printers, with the system default preselected. "Printer Properties" opens the OS or driver dialog where the platform supports it.
- **UI location:** File › Print › Printer.
- **Inputs/outputs:** OS printer list.
- **Edge cases:** A printer that disappears while the view is open is reported when printing.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-PRN-001

## PDF export

### XCT-PDF-001 — Export to PDF
- **User task:** Produce a PDF of the document to share or archive.
- **Behavior:** File › Export › PDF (also Save As with type PDF) writes a PDF that matches the print layout of the current print settings. Each editor sets the default scope (Grid: active sheet(s); Page: whole document; Deck: all slides). Fonts are embedded where their license allows (XCT-FNT-005). An option opens the PDF in the system viewer after export.
- **UI location:** File › Export › Create PDF; File › Save As › PDF.
- **Inputs/outputs:** Document → `.pdf` file.
- **Edge cases:** A font that cannot be embedded is rendered as outlines or bitmaps (XCT-FNT-005), or substituted with a warning. An empty selection or empty sheet produces an error message rather than an empty PDF. The output must not include hidden sheets, rows or slides unless the editor's options say so.
- **OOXML mapping:** none (output format)
- **Tier:** MVP
- **Depends on:** XCT-PRN-001, XCT-FNT-005

### XCT-PDF-002 — PDF options: range and content
- **User task:** Export only part of a document, or include extra content.
- **Behavior:** An Options dialog offers page range (all / current page / from–to), selection only, and editor extras (Grid: entire workbook / selection; Page: include document properties and comments as markup; Deck: notes pages, handouts).
- **UI location:** Export PDF dialog › Options.
- **Inputs/outputs:** Option values.
- **Edge cases:** A page range beyond the last page is clamped to the last page.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** XCT-PDF-001

### XCT-PDF-003 — PDF bookmarks from headings
- **User task:** Navigate the exported PDF by its outline.
- **Behavior:** In Page, the "Create bookmarks using" option builds PDF outline entries from heading styles or from document bookmarks, matching the reference option. In Deck, slide titles may create outline entries.
- **UI location:** Export PDF › Options › Create bookmarks using.
- **Inputs/outputs:** Heading hierarchy (PAG-STY entries) → PDF outline.
- **Edge cases:** Empty headings are skipped.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** XCT-PDF-002

### XCT-PDF-004 — Tagged (accessible) PDF
- **User task:** Produce a PDF that screen readers can navigate.
- **Behavior:** The "Document structure tags for accessibility" option writes a tagged PDF: reading order, headings, lists, tables, and alternative text for images (XCT-ACC-005).
- **UI location:** Export PDF › Options.
- **Inputs/outputs:** Document structure → PDF structure tree.
- **Edge cases:** Grid exports tag tables by sheet [UNVERIFIED: depth of reference tagging for spreadsheets].
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** XCT-PDF-002, XCT-ACC-005

### XCT-PDF-005 — PDF/A archival output
- **User task:** Create a long-term archival PDF.
- **Behavior:** The "ISO 19005-1 compliant (PDF/A)" option produces a PDF/A file: all fonts embedded, no external dependencies, no encryption.
- **UI location:** Export PDF › Options.
- **Inputs/outputs:** PDF/A file.
- **Edge cases:** If a non-embeddable font is used, the export is refused or the text is rasterized, with a warning.
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** XCT-PDF-002

## Autosave and crash recovery

### XCT-ASV-001 — Periodic AutoRecover snapshots
- **User task:** Lose as little work as possible after a crash or power failure.
- **Behavior:** Every N minutes (default 10, user-settable as in XCT-ASV-003), each document with unsaved changes is written as a recovery snapshot into `recovery/` of the data folder (SHL-PRT-001), together with the original path. Snapshots are written to a temporary name and then renamed atomically. On a normal save or Don't Save, the document's snapshot is deleted. The original file is never overwritten by AutoRecover. Cloud AutoSave does not exist, since the product is offline.
- **UI location:** Settings › Save & Recovery (SHL-SET-001).
- **Inputs/outputs:** Snapshot files in the native format of the editor.
- **Edge cases:** Snapshot writing must not block typing for a noticeable time. A full disk is reported once per session. Read-only data folder → recovery is disabled, with a warning (SHL-PRT-002).
- **OOXML mapping:** Snapshots use the same OOXML packages as normal saves.
- **Tier:** MVP
- **Depends on:** SHL-PRT-001, SHL-SET-001

### XCT-ASV-002 — Document recovery after a crash
- **User task:** Get back unsaved work after the program closed unexpectedly.
- **Behavior:** On start, if snapshots exist with no matching clean exit, a Document Recovery pane lists each document with its name, original path and snapshot time. The user can open a snapshot (as an untitled copy marked "Recovered"), save it, or delete it. Snapshots that are not handled stay available until the user dismisses them.
- **UI location:** Start-up › Document Recovery pane.
- **Inputs/outputs:** Snapshot files.
- **Edge cases:** A corrupt snapshot is listed as "cannot be recovered" and can be deleted. If the original file changed after the snapshot, both are kept and the user is warned.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-ASV-001

### XCT-ASV-003 — AutoRecover settings
- **User task:** Trade safety against performance.
- **Behavior:** Two options. "Save AutoRecover information every [n] minutes", a checkbox plus an integer from 1 to 120 [range is a product choice]. "Keep the last autorecovered version if I close without saving", a checkbox that keeps the last snapshot when the user chooses Don't Save, matching the reference option.
- **UI location:** Settings › Save & Recovery.
- **Inputs/outputs:** Settings values.
- **Edge cases:** Turning AutoRecover off asks for confirmation and deletes nothing.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** XCT-ASV-001

### XCT-ASV-004 — Backup copy on save
- **User task:** Keep the previous version of a file when saving.
- **Behavior:** An optional "Always create backup copy" setting renames the existing file to a backup name (for example `name.bak.xlsx`) before writing the new version [naming: see OQ list].
- **UI location:** Settings › Save & Recovery.
- **Inputs/outputs:** Backup file next to the document.
- **Edge cases:** Saving to a read-only folder fails without leaving a partial file.
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** XCT-ASV-001

### XCT-ASV-005 — Safe save
- **User task:** Never end up with a half-written file.
- **Behavior:** Every save writes to a temporary file in the target folder, flushes it, and then replaces the original atomically where the OS allows. If any step fails, the original stays intact and the error is shown.
- **UI location:** none (behavior of Save).
- **Inputs/outputs:** Target file.
- **Edge cases:** Some network or removable file systems do not support atomic replacement; a fallback order must be defined (see OQ list).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** none

## Internationalization and locale

### XCT-LOC-001 — Locale-aware parsing and display
- **User task:** Type and read numbers and dates the way the user's region writes them.
- **Behavior:** Input of numbers, dates, times, percentages and currency is parsed with the active regional format. Display of unformatted values (General) also uses it. Examples: decimal separator `.` vs `,`, thousands separator `,`/`.`/space, and date order D/M/Y vs M/D/Y. The default regional format follows the OS. Files store values locale-independently, so a file opened in another region shows the same values in that region's notation.
- **UI location:** Settings › Language & Region; affects all editors.
- **Inputs/outputs:** Locale data (separators, date order, month/day names, currency symbol).
- **Edge cases:** Ambiguous dates such as 03/04 are resolved by the active date order. Text that cannot be parsed stays text (GRD-CEL entries). CSV import has its own locale choice (GRD-IO entries).
- **OOXML mapping:** Values stored invariantly (`<v>` in `xl/worksheets/sheetN.xml`); number formats in `xl/styles.xml` › `numFmts`, with locale tags inside format codes such as `[$-410]`.
- **Tier:** MVP
- **Depends on:** none

### XCT-LOC-002 — Override decimal and thousands separators
- **User task:** Use different separators from the OS setting, only in this program.
- **Behavior:** "Use system separators" is on by default. When it is off, the user enters a decimal separator and a thousands separator that apply to input and display in all editors, matching the reference option in Advanced options.
- **UI location:** Settings › Language & Region › Separators.
- **Inputs/outputs:** Two characters.
- **Edge cases:** The same character for both separators is rejected. The change also affects the function-argument separator when that is derived from the locale (XCT-LOC-003) and the CSV field delimiter default (GRD-IO entries). This interaction must be shown to the user.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** XCT-LOC-001, SHL-SET-001

### XCT-LOC-003 — Formula argument and array separators
- **User task:** Type formulas with the separator conventions of the user's region.
- **Behavior:** In regions where the decimal separator is a comma, the reference uses `;` between function arguments (=SUM(A1;B1)), and `,` elsewhere. Array constants use locale-dependent column and row separators. The product shows and accepts the locale form in the formula bar, and always stores the invariant form (`,` between arguments, `,` between columns, `;` between rows) in OOXML.
- **UI location:** Formula bar, cell editing (Grid); field codes (Page).
- **Inputs/outputs:** Formula text ↔ invariant formula.
- **Edge cases:** Pasting a formula typed in the other convention is converted only when it is unambiguous. Otherwise it is kept as text with a warning [UNVERIFIED as reference behavior].
- **OOXML mapping:** `xl/worksheets/sheetN.xml` › `c/f` holds the invariant formula text.
- **Tier:** MVP
- **Depends on:** XCT-LOC-001, GRD-FX-001

### XCT-LOC-004 — Localized function names
- **User task:** Type function names in the user's language (for example Italian `SOMMA` instead of `SUM`).
- **Behavior:** The reference shows function names in the UI language of the installation. Italian Excel shows `SOMMA` for `SUM`, and files always store the English names. The product needs a function-name table per supported language, used for display, input, autocomplete and the Insert Function dialog, while the file stays in English. LibreOffice offers a "Use English function names" switch for the same problem. Whether the product localizes function names, and which languages it covers, is undecided (see OQ list).
- **UI location:** Settings › Language & Region › Function names: English / Localized.
- **Inputs/outputs:** Name tables per language.
- **Edge cases:** Localized names can contain non-ASCII characters and dots. Names must be unambiguous within one language. A formula pasted from another language is not translated automatically.
- **OOXML mapping:** Always English names in `c/f`; newer functions carry the `_xlfn.` prefix in the file (GRD-FX entries).
- **Tier:** V2
- **Depends on:** XCT-LOC-003, XCT-LOC-008

### XCT-LOC-005 — Invariant storage of locale-dependent content
- **User task:** Exchange files with people in other countries without values changing.
- **Behavior:** Numbers, dates (as serial numbers), booleans and formulas are stored in invariant form. Only number-format codes carry locale tags. On open, the product never reinterprets stored values using the current locale.
- **UI location:** none
- **Inputs/outputs:** File content.
- **Edge cases:** CSV and plain-text files have no invariant form, so they use explicit import options (GRD-IO entries).
- **OOXML mapping:** `c/@t` and `c/v` cell value encoding; `xl/workbook.xml` › `workbookPr/@date1904` (GRD-FX entries).
- **Tier:** MVP
- **Depends on:** XCT-LOC-001

### XCT-LOC-006 — Right-to-left and complex scripts
- **User task:** Write Arabic or Hebrew text, or mix it with Latin text.
- **Behavior:** Bidirectional text layout, right-to-left paragraph direction in Page and Deck, right-to-left sheet direction in Grid, and shaping of complex scripts.
- **UI location:** Page: Home › Paragraph › Right-to-left; Grid: Page Layout › Sheet Right-to-Left [UNVERIFIED control name].
- **Inputs/outputs:** Text and direction attributes.
- **Edge cases:** Mixed-direction runs in one paragraph; numbers inside RTL text.
- **OOXML mapping:** `w:bidi` (paragraph), `w:rtl` (run); `sheetView/@rightToLeft`; `a:pPr/@rtl`.
- **Tier:** V2
- **Depends on:** XCT-FNT-001

### XCT-LOC-007 — Input method editors (IME)
- **User task:** Type Chinese, Japanese or Korean text.
- **Behavior:** In-place composition through the OS IME in every text input area: cells, formula bar, document body, slide text, dialogs.
- **UI location:** OS IME.
- **Inputs/outputs:** Composed text.
- **Edge cases:** Composition must not trigger shortcuts or autocomplete until it is committed.
- **OOXML mapping:** `w:eastAsia` font slots and language attributes.
- **Tier:** V1
- **Depends on:** XCT-FNT-001

### XCT-LOC-008 — Translatable UI strings
- **User task:** (Indirect.) Make it possible to ship the UI in other languages.
- **Behavior:** All UI strings, including ribbon labels, dialogs, error messages and screen-reader names, come from external string tables with English as the source. Layouts allow labels about 40% longer than English [UNVERIFIED rule of thumb; product decision]. The UI language is chosen in SHL-SET-007.
- **UI location:** none
- **Inputs/outputs:** String tables.
- **Edge cases:** Plural forms and right-to-left UI layouts.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** none

## Accessibility

### XCT-ACC-001 — Full keyboard operation
- **User task:** Use every feature without a mouse.
- **Behavior:** Every command can be reached from the keyboard. Alt shows KeyTips on the ribbon tabs (XCT-ACC-007). F6 cycles focus between the document, the ribbon, panes and the status bar. Tab and Shift+Tab move within dialogs. Esc closes menus and dialogs. Focus is always visible.
- **UI location:** Global.
- **Inputs/outputs:** none
- **Edge cases:** Floating objects such as shapes and charts must be selectable by keyboard (Tab cycles objects in Deck).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** none

### XCT-ACC-002 — Screen-reader support
- **User task:** Use the product with a screen reader.
- **Behavior:** UI controls expose their name, role, state and value through the platform accessibility API (UI Automation, NSAccessibility, AT-SPI). Document content is exposed too: cell address and value in Grid, text with formatting in Page, and slide objects in reading order in Deck.
- **UI location:** Global.
- **Inputs/outputs:** none
- **Edge cases:** Large sheets must expose only the visible region and the current cell, to stay responsive.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** XCT-ACC-001

### XCT-ACC-003 — High contrast and OS display settings
- **User task:** See the UI clearly with low vision.
- **Behavior:** The program honors the OS high-contrast theme, text scaling and reduced-motion setting. It disables UI animations and slide-transition previews in the editor when reduced motion is requested. Slide-show playback still follows the deck.
- **UI location:** Global.
- **Inputs/outputs:** OS settings.
- **Edge cases:** Document colors are not changed by high contrast. Only the UI chrome changes.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** SHL-SET-006

### XCT-ACC-004 — Zoom
- **User task:** Enlarge or shrink the view.
- **Behavior:** Each window has a zoom level from 10% to 400% (the reference range), set with a status-bar slider, a zoom dialog, or Ctrl+mouse wheel. Zoom changes only the view, never print or export output.
- **UI location:** Status bar › zoom slider; View › Zoom.
- **Inputs/outputs:** Zoom percentage; saved per sheet or document view.
- **Edge cases:** Each editor adds fit modes (Page: page width / whole page; Deck: fit slide).
- **OOXML mapping:** `sheetView/@zoomScale` (Grid); `w:zoom` in `word/settings.xml` (Page); `p:viewPr` in `ppt/viewProps.xml` (Deck).
- **Tier:** MVP
- **Depends on:** none

### XCT-ACC-005 — Alternative text for objects
- **User task:** Describe images, charts and shapes for people who cannot see them.
- **Behavior:** An Alt Text pane edits the description of the selected object, with a "Mark as decorative" checkbox. Alt text is saved with the file and used by screen readers and tagged PDF export (XCT-PDF-004). No automatic AI-generated description exists, since AI features are OUT.
- **UI location:** Object context menu › View Alt Text; Review › Accessibility.
- **Inputs/outputs:** Description text.
- **Edge cases:** Group objects carry their own alt text in addition to their children.
- **OOXML mapping:** `xdr:cNvPr/@descr`, `pic:cNvPr/@descr`, `p:cNvPr/@descr`; the decorative flag as an extension element [UNVERIFIED exact element name].
- **Tier:** V1
- **Depends on:** XCT-ACC-002

### XCT-ACC-006 — Accessibility checker
- **User task:** Find accessibility problems before sharing a file.
- **Behavior:** A pane lists issues grouped as errors, warnings and tips (for example missing alt text, low contrast, tables without headers, empty slide titles). Each issue has a "go to" action and a short fix hint. It runs entirely offline, with rule-based checks only.
- **UI location:** Review › Accessibility › Check Accessibility.
- **Inputs/outputs:** Document → issue list.
- **Edge cases:** The rule set is versioned. Results update when issues are fixed.
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** XCT-ACC-005

### XCT-ACC-007 — KeyTips on the ribbon
- **User task:** Reach ribbon commands by letter sequences.
- **Behavior:** Pressing Alt shows a letter badge on each ribbon tab. Typing that letter opens the tab and shows badges on its commands. Esc goes back one level, and Alt again hides the badges. Badges are defined per command and per language.
- **UI location:** Ribbon.
- **Inputs/outputs:** KeyTip tables.
- **Edge cases:** On macOS the reference uses a different activation key [UNVERIFIED].
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** XCT-ACC-001

## Fonts

### XCT-FNT-001 — System font enumeration and font picker
- **User task:** Pick any font installed on the computer.
- **Behavior:** The font list shows the OS-installed fonts, the fonts bundled with the product (XCT-FNT-003), and fonts in the data folder `fonts/` (SHL-PRT-001), each name drawn in its own typeface. A "Theme fonts" section lists the document's theme heading and body fonts, and a "Recently used" section follows. No cloud fonts are offered or downloaded.
- **UI location:** Home › Font › Font box in each editor.
- **Inputs/outputs:** Font catalog.
- **Edge cases:** Fonts that cannot be rendered are hidden. Very large font collections must not block start-up (lazy loading).
- **OOXML mapping:** `xl/styles.xml` › `fonts`; `w:rFonts`; `a:latin`/`a:ea`/`a:cs`; theme fonts in `theme1.xml` › `a:fontScheme`.
- **Tier:** MVP
- **Depends on:** none

### XCT-FNT-002 — Missing-font substitution
- **User task:** Open a file that uses fonts not present on this computer.
- **Behavior:** A missing font is replaced for display with the closest available font, using metric-compatible fallbacks first when they are bundled. The font name stays unchanged in the document, so saving keeps the original name. The font box shows the missing name in a distinct style.
- **UI location:** Font box; an optional "Font substitution" report under File › Info [V2 sub-feature].
- **Inputs/outputs:** Font-matching table.
- **Edge cases:** Different text widths change line breaks and pagination. This is expected and must not alter stored content.
- **OOXML mapping:** `word/fontTable.xml` hints (panose, family, charset) help matching.
- **Tier:** MVP
- **Depends on:** XCT-FNT-001

### XCT-FNT-003 — Bundled fonts
- **User task:** Get consistent layout on any computer, including Linux systems with few fonts.
- **Behavior:** The portable package includes a small set of fonts under redistributable licenses, ideally metric-compatible with common Office default fonts. Which fonts, and under which licenses, is undecided (see OQ list). Bundled fonts are loaded privately by the program and never installed into the OS.
- **UI location:** Font box (marked as bundled); About › third-party notices (SHL-WIN-005).
- **Inputs/outputs:** Font files inside the program folder.
- **Edge cases:** A font with the same name installed in the OS takes precedence [product decision; see OQ list].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-FNT-001

### XCT-FNT-004 — Embedded fonts in documents
- **User task:** Show or keep fonts embedded in received Page/Deck files, and embed fonts when sharing.
- **Behavior:** On open, embedded fonts in `.docx`/`.pptx` are used for display while the document is open, if their embedding permission allows it. On save, embedded fonts are kept when they are still in use. The reference "Embed fonts in the file" option, with sub-options "only characters used" and "do not embed common system fonts", is offered for Page and Deck. Embedding respects each font's license flags (non-embeddable, preview/print, editable, installable).
- **UI location:** Settings › Page / Deck › Preserve fidelity › Embed fonts in the file.
- **Inputs/outputs:** Font parts in the package.
- **Edge cases:** Preview/print-only fonts make the document read-only for text in that font [UNVERIFIED as exact reference behavior]. Subset fonts cannot be used for new characters.
- **OOXML mapping:** `word/fonts/*.odttf` with `w:embedRegular` etc. in `word/fontTable.xml`; `ppt/fonts/*.fntdata` with `p:embeddedFontLst` in `ppt/presentation.xml`.
- **Tier:** V2
- **Depends on:** XCT-FNT-001

### XCT-FNT-005 — Font embedding in PDF export
- **User task:** Get PDFs that look the same everywhere.
- **Behavior:** PDF export embeds subsets of the used fonts when their license allows it. Otherwise text is drawn as bitmaps or outlines, following the reference option "Bitmap text when fonts may not be embedded", or the reader substitutes a font if that option is off.
- **UI location:** Export PDF › Options.
- **Inputs/outputs:** Fonts → PDF font objects.
- **Edge cases:** Text drawn as bitmap is not searchable, and the user is warned about this.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-FNT-001

## Proofing

### XCT-SPL-001 — Spelling check with offline dictionaries
- **User task:** Find and fix spelling mistakes.
- **Behavior:** Words not found in the dictionary of the text's language get a wavy underline. The right-click menu offers suggestions, Ignore, Ignore All and Add to Dictionary. A Spelling pane (F7) steps through the issues. Dictionaries are local files (bundled, or added to the data folder `dictionaries/`). The user dictionary is stored in the data folder.
- **UI location:** Review › Proofing › Spelling; F7; context menu.
- **Inputs/outputs:** Dictionaries; the user's custom dictionary.
- **Edge cases:** Text in a language with no dictionary is not marked. Grid checks text cells only, never formulas. Grammar checking is not specified (V2 at most).
- **OOXML mapping:** Language tags: `w:lang`, `a:rPr/@lang`.
- **Tier:** V1
- **Depends on:** SHL-PRT-001

### XCT-SPL-002 — AutoCorrect
- **User task:** Fix common typing mistakes automatically.
- **Behavior:** A replacement list (for example "teh" → "the"), automatic capitalization of the first word of a sentence, and correction of "TWo INitial CApitals". Each rule can be turned off. Ctrl+Z right after a correction reverts it.
- **UI location:** Settings › Proofing › AutoCorrect Options.
- **Inputs/outputs:** Replacement list in the data folder.
- **Edge cases:** Grid applies AutoCorrect only to text entry, not formulas.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** XCT-UND-001

## Find and replace

### XCT-FND-001 — Shared find/replace engine
- **User task:** Find text and optionally replace it.
- **Behavior:** A Find and Replace dialog with "find what" and "replace with" fields, Find Next, Find All (a result list in Grid and Page), Replace and Replace All. Options: match case and whole word. Each editor defines its search scope (Grid adds within sheet/workbook, search by rows/columns, and look in formulas/values; see GRD-DAT entries). Replace All is one undo step.
- **UI location:** Home › Editing › Find & Select (Grid) / Find, Replace (Page, Deck); Ctrl+F, Ctrl+H.
- **Inputs/outputs:** Search pattern and options.
- **Edge cases:** Search wraps at the end with a notice. Hidden content follows each editor's rule.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-UND-001

### XCT-FND-002 — Wildcards and special characters
- **User task:** Search with patterns.
- **Behavior:** Grid uses `?` (one character), `*` (any sequence) and `~` (escape), the same convention as wildcard-capable functions (GRD-FX entries). Page offers "Use wildcards" and special-character codes such as paragraph marks and tabs [V2 sub-scope]. Regular expressions are not offered by the reference.
- **UI location:** Find and Replace › More › options.
- **Inputs/outputs:** Pattern.
- **Edge cases:** Escaped wildcards (`~*`) match the literal character.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** XCT-FND-001

## Diagnostic logging

Requirement added by the product owner on 2026-11-16 to support testing and maintenance: reading the logs should make fixes and requirement changes faster and better targeted. This is a product requirement, not reference behavior.

### XCT-LOG-001 — Diagnostic log files
- **User task:** Give testers and maintainers a precise record of what the program did.
- **Behavior:**
  - All processes (launcher and every editor) append to one log file per day in the `logs` folder of the data folder (SHL-PRT-001).
  - Each line is one event: local time with milliseconds and UTC offset, level (ERROR, WARN, INFO, DEBUG, TRACE), process role and id (for example `table#4521`), source (core module, or `ui::<scope>` for the interface), and the message.
  - Logged events include: start and exit with version, OS and mode; data-folder changes; settings changes; app launches; failed backend commands; uncaught interface errors and rejected promises; core crashes (panics).
  - Lines produced before the data folder is known are buffered and written once it is.
  - Files older than the retention period are deleted at start; one day's file is capped and continues in numbered files.
- **UI location:** none (files on disk); see XCT-LOG-002.
- **Inputs/outputs:** Text files `anacleth-YYYY-MM-DD.log`.
- **Edge cases:** Logs never leave the computer and are never sent anywhere. Document contents are not logged by default; at the most detailed levels, user actions may be described, so the user is told what logs contain. Several processes write to the same file safely (one append per line).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** SHL-PRT-001

### XCT-LOG-002 — Log settings and access
- **User task:** Choose how much detail is logged and find the files quickly.
- **Behavior:** Settings › Diagnostic log offers the detail level (errors only, errors and warnings, normal, detailed, everything; default normal), the number of days to keep (default 14; 0 keeps everything) and "Open log folder", which opens the folder in the system file manager. Changes apply immediately to the current process and to processes started afterwards.
- **UI location:** Launcher › Settings › Diagnostic log.
- **Inputs/outputs:** Settings `log_level`, `log_retention_days`.
- **Edge cases:** Before a data folder is chosen, the log folder cannot be opened, and a message says so.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-LOG-001, SHL-SET-001

## Sources
- https://support.microsoft.com/en-us/office/undo-redo-or-repeat-an-action-84bdb9bc-4e23-4f06-ba78-f7b893eb2d28
- https://support.microsoft.com/en-us/office/copy-and-paste-using-the-office-clipboard-714a72af-1ad4-450f-8708-c2931e73ec8a
- https://support.microsoft.com/en-us/office/save-or-convert-to-pdf-or-xps-in-office-desktop-apps-d85416c5-7d77-4fd6-a216-6f4bf7c7c110
- https://support.microsoft.com/en-us/office/help-protect-your-files-in-case-of-a-crash-551c29b1-6a4b-4415-a3ff-a80415b92f99
- https://support.microsoft.com/en-us/excel/change-the-character-used-to-separate-thousands-or-decimals
- https://support.microsoft.com/en-US/Excel/advanced-options
- https://learn.microsoft.com/en-us/troubleshoot/microsoft-365-apps/excel/formula-errors
- https://support.microsoft.com/it-it/excel/functions/sum-function
- https://help.libreoffice.org/latest/en-US/text/shared/optionen/01060900.html
- https://support.microsoft.com/en-us/office/fonts/benefits-of-embedding-custom-fonts
- https://support.microsoft.com/en-us/accessibility/windows/use-the-keyboard-to-work-with-the-ribbon
- https://support.microsoft.com/en-us/office/use-a-screen-reader-with-the-accessibility-checker-4be102bf-8bb1-47f6-a5b8-3e055aa5b342
- https://support.microsoft.com/en-us/excel/functions/translate-function
- https://ecma-international.org/publications-and-standards/standards/ecma-376/
- https://support.microsoft.com/en-us/office/collab-files/save-back-up-and-recover-a-file-in-microsoft-office
