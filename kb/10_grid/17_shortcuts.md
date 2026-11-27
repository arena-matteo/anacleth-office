---
id: GRD-KEY
title: Grid keyboard shortcuts
app: grid
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/10_grid/10_ui-layout.md, kb/10_grid/11_cell-model-data-entry.md, kb/10_grid/13_formula-engine.md, kb/40_cross-cutting.md, kb/90_handoff/open-questions.md]
sources_count: 1
---

# Grid keyboard shortcuts

Each entry groups related key bindings. Every binding names the feature ID it triggers; the binding's tier is the tier of the entry unless the target feature has a later tier, in which case the binding ships with that feature. Notation:

- "Win" is the binding listed on the reference's Windows page. "Mac" is the binding listed on the reference's macOS page; "—" means the macOS page lists none.
- Linux uses the Win binding. This is a product decision recorded in the open questions, not a reference fact.
- Bindings not found in the fetched reference page carry [UNVERIFIED].
- Bindings that only exist for features the product excludes (macros, VBA editor, Power Query, Power Pivot, Copilot, Smart Lookup) are listed in GRD-KEY-016 as OUT.

### GRD-KEY-001 — Shortcut model and platform mapping
- **User task:** Use familiar keys on every operating system.
- **Behavior:** One command table maps each command to a default binding per platform. Bindings are chords (Ctrl+B) or sequences (Alt, H, B for KeyTips, XCT-ACC-007). On macOS, Cmd replaces Ctrl where the reference macOS page does so; other bindings keep Ctrl. Dialogs follow OS conventions (Tab, Shift+Tab, Space, Enter, Esc). Shortcuts are shown in tooltips and menus.
- **UI location:** Tooltips, context menus, Help › Keyboard shortcuts (local help page).
- **Inputs/outputs:** Command table.
- **Edge cases:** OS-reserved combinations (for example macOS Mission Control on Ctrl+arrow, or Linux desktop bindings) can shadow a binding; the product must document alternates. User remapping is V2 (GRD-KEY-015).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-ACC-001

### GRD-KEY-002 — File and window commands
- **User task:** Open, save, print and close without the mouse.
- **Behavior:**
  - New workbook: Win Ctrl+N [UNVERIFIED Win], Mac Cmd+N or Ctrl+N → SHL-LCH-002.
  - Open: Win Ctrl+O, Mac Cmd+O or Ctrl+O → SHL-LCH-003.
  - Save: Win Ctrl+S, Mac Cmd+S or Ctrl+S → GRD-IO-002.
  - Save As: Win F12, Mac Cmd+Shift+S or F12 → GRD-IO-002.
  - Print / print preview: Win Ctrl+P [UNVERIFIED Win], Mac Cmd+P or Ctrl+P → XCT-PRN-001.
  - Close workbook: Win Ctrl+W or Ctrl+F4, Mac Cmd+W or Ctrl+W → SHL-WIN-003.
  - Quit: Win Alt+F4, Mac Cmd+Q → SHL-WIN-003.
  - Switch window: Win Ctrl+F6 / Ctrl+Shift+F6, Mac — [UNVERIFIED] → SHL-WIN-002.
- **UI location:** Global.
- **Inputs/outputs:** Commands.
- **Edge cases:** Ctrl+W on the last window closes the document but keeps the launcher [product decision, SHL-WIN-003].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-KEY-001, SHL-WIN-003, GRD-IO-002

### GRD-KEY-003 — Undo, redo, repeat, clipboard
- **User task:** Reverse mistakes and move content.
- **Behavior:**
  - Undo: Win Ctrl+Z, Mac Cmd+Z or Ctrl+Z → XCT-UND-001.
  - Redo / repeat: Win Ctrl+Y (also F4 outside formula editing), Mac Cmd+Y, Ctrl+Y or Cmd+Shift+Z → XCT-UND-001, XCT-UND-003.
  - Cut, copy, paste: Win Ctrl+X / Ctrl+C / Ctrl+V, Mac Cmd or Ctrl with the same letters → GRD-CEL-014.
  - Paste Special dialog: Win Ctrl+Alt+V, Mac Cmd+Ctrl+V, Ctrl+Option+V or Cmd+Option+V → GRD-CEL-015. Inside the dialog, letter keys pick the option: A all, F formulas, V values, T formats, C comments and notes, N validation, H all using source theme, X all except borders, W column widths, R formulas and number formats, U values and number formats → GRD-CEL-015.
- **UI location:** Global; Paste Special dialog.
- **Inputs/outputs:** Commands.
- **Edge cases:** Ctrl+Y on an empty redo stack repeats the last action (reference behavior).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-UND-001, GRD-CEL-014, GRD-CEL-015

### GRD-KEY-004 — Moving around the sheet
- **User task:** Navigate large sheets quickly.
- **Behavior:**
  - Arrow keys: one cell; Tab / Shift+Tab: right / left (unlocked cells only on a protected sheet) → GRD-CEL-007.
  - Edge of data region: Win Ctrl+Arrow, Mac Cmd+Arrow → GRD-CEL-007.
  - End mode: End, then an arrow → GRD-CEL-007, GRD-UI-005.
  - Start of row: Home; start of sheet: Ctrl+Home; last used cell: Ctrl+End (MacBook variants with Fn) → GRD-CEL-007.
  - Screen down / up: Page Down / Page Up; screen right / left: Win Alt+Page Down / Alt+Page Up, Mac Option+Page Down / Option+Page Up → GRD-UI-001.
  - Next / previous sheet: Ctrl+Page Down / Ctrl+Page Up (Mac also Option+Right / Option+Left) → GRD-SHT-007.
  - Go To: F5 (Mac also Ctrl+G) → GRD-CEL-007.
  - Scroll to the active cell: Mac Ctrl+Delete; Win — [UNVERIFIED] → GRD-UI-001.
  - Drop-down list of a validated cell: Win Alt+Down → GRD-DAT-011. AutoComplete list: Mac Option+Down → GRD-CEL-005.
- **UI location:** Grid.
- **Inputs/outputs:** Active cell.
- **Edge cases:** With Scroll Lock on, arrows scroll the view instead of moving the active cell (status bar indicator).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-CEL-007, GRD-SHT-007

### GRD-KEY-005 — Selection
- **User task:** Select ranges, rows, columns and sheets from the keyboard.
- **Behavior:**
  - Extend by one cell: Shift+Arrow; to data edge: Ctrl+Shift+Arrow (Mac Cmd+Shift+Arrow [UNVERIFIED Mac]) → GRD-CEL-006.
  - Extend mode: F8; add mode: Shift+F8 → GRD-CEL-006, GRD-UI-005.
  - Whole column: Ctrl+Space; whole row: Shift+Space → GRD-CEL-006.
  - Current region / whole sheet: Ctrl+A (repeat to grow), Ctrl+Shift+Space; current region: Ctrl+Shift+* → GRD-CEL-006.
  - Extend to sheet start / last used cell: Ctrl+Shift+Home / Ctrl+Shift+End → GRD-CEL-006.
  - Group with next / previous sheet: Ctrl+Shift+Page Down / Page Up → GRD-SHT-006.
  - All objects when one object is selected: Ctrl+Shift+Space → GRD-UI-001.
- **UI location:** Grid.
- **Inputs/outputs:** Selection.
- **Edge cases:** Inside a table, Ctrl+A first selects the table data, then the table with headers, then the sheet.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-CEL-006

### GRD-KEY-006 — Entering and editing cells
- **User task:** Type data and edit cell content efficiently.
- **Behavior:**
  - Edit active cell: F2 (in a formula, F2 also toggles point mode) → GRD-CEL-004.
  - Edit in formula bar: Win Ctrl+F2 → GRD-UI-003. Expand or collapse formula bar: Ctrl+Shift+U → GRD-UI-003.
  - Commit and move down / up / right / left: Enter / Shift+Enter / Tab / Shift+Tab (Mac Return) → GRD-CEL-002.
  - Cancel entry: Esc → GRD-CEL-002.
  - Line break in a cell: Win Alt+Enter, Mac Option+Return or Ctrl+Option+Return → GRD-CEL-002.
  - Fill selection with the entry: Win Ctrl+Enter, Mac Cmd+Return or Ctrl+Return → GRD-CEL-002.
  - Fill down / right: Ctrl+D / Ctrl+R (Mac also Cmd+D / Cmd+R) → GRD-CEL-010. Win Ctrl+R [UNVERIFIED Win; the Windows page lists Ctrl+D only].
  - Copy formula from the cell above: Ctrl+'; copy value from the cell above: Ctrl+Shift+" → GRD-CEL-002.
  - Current date: Ctrl+; ; current time: Win Ctrl+Shift+:, Mac Cmd+; → GRD-CEL-003.
  - Flash Fill: Ctrl+E → GRD-CEL-013.
  - Clear contents: Delete → GRD-CEL-019.
- **UI location:** Grid, formula bar.
- **Inputs/outputs:** Cell content.
- **Edge cases:** Ctrl+Enter on a multi-cell selection writes the same constant or a relative formula to all cells.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-CEL-002, GRD-CEL-004

### GRD-KEY-007 — Structure: cells, rows, columns, sheets
- **User task:** Insert, delete and hide structure.
- **Behavior:**
  - Insert cells dialog: Win Ctrl+Shift++, Mac Ctrl+Shift+= → GRD-CEL-017.
  - Delete cells dialog: Ctrl+- (Mac also Cmd+-) → GRD-CEL-017.
  - Hide rows / columns: Ctrl+9 / Ctrl+0 → GRD-FMT-012.
  - Insert sheet: Shift+F11 (Win also Alt+Shift+F1) → GRD-SHT-001.
  - Group/outline symbols on or off: Ctrl+8 → GRD-DAT-017.
- **UI location:** Grid.
- **Inputs/outputs:** Structural edits.
- **Edge cases:** Ctrl+0 may be intercepted by the OS input-method switcher on some Windows configurations [UNVERIFIED].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-CEL-017, GRD-SHT-001

### GRD-KEY-008 — Character and cell formatting
- **User task:** Format without opening dialogs.
- **Behavior:**
  - Format Cells dialog: Ctrl+1 (Mac Cmd+1) → GRD-FMT-014; font tab: Win Ctrl+Shift+F → GRD-FMT-014.
  - Bold: Ctrl+B or Ctrl+2; italic: Ctrl+I or Ctrl+3; underline: Ctrl+U or Ctrl+4; strikethrough: Ctrl+5 (Mac Cmd+B, Cmd+I, Cmd+U) → GRD-FMT-001.
  - Outline border: Ctrl+Shift+&; remove outline border: Ctrl+Shift+_ → GRD-FMT-005.
  - Font size up / down: Mac Shift+Cmd+> / Shift+Cmd+<; Win — [UNVERIFIED] → GRD-FMT-001.
  - Align center / left: Mac Cmd+E / Cmd+L; Win KeyTips Alt, H, A, C → GRD-FMT-006.
  - Fill color: Win KeyTips Alt, H, H → GRD-FMT-003. Borders menu: Alt, H, B → GRD-FMT-005.
- **UI location:** Grid.
- **Inputs/outputs:** Formats.
- **Edge cases:** Mac Cmd+L aligns left in the formatting context, while Ctrl+L defines a name in the formula context (reference macOS page).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-FMT-001, GRD-FMT-014

### GRD-KEY-009 — Number format shortcuts
- **User task:** Apply common number formats in one keystroke.
- **Behavior:** Ctrl+Shift+~ General; Ctrl+Shift+$ Currency with two decimals; Ctrl+Shift+% Percentage with no decimals; Ctrl+Shift+^ Scientific with two decimals; Ctrl+Shift+# Date (day, month, year); Ctrl+Shift+@ Time (hour, minute, AM/PM); Ctrl+Shift+! Number with two decimals and thousands separator → GRD-NUM-005.
- **UI location:** Grid.
- **Inputs/outputs:** Number format.
- **Edge cases:** On non-US keyboards the shifted symbols sit on other keys; the binding follows the character, not the physical key [UNVERIFIED reference behavior; product decision].
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** GRD-NUM-005

### GRD-KEY-010 — Formulas
- **User task:** Build formulas quickly.
- **Behavior:**
  - Start a formula: = → GRD-FX-001.
  - Cycle absolute/relative reference: F4 (Mac also Cmd+T) → GRD-FX-010.
  - AutoSum: Win Alt+=, Mac Shift+Cmd+T → GRD-FX-001.
  - Insert Function: Shift+F3 → GRD-FX-044. Function Arguments after a function name: Ctrl+A → GRD-FX-044. Argument names and parentheses: Win Ctrl+Shift+A → GRD-FX-043.
  - Paste Name: F3 → GRD-FX-015. Define Name: Win KeyTips Alt, M, M, D; Mac Cmd+F3 or Ctrl+L → GRD-FX-014. Create names: Mac Cmd+Shift+F3 → GRD-FX-015.
  - Legacy array formula: Win Ctrl+Shift+Enter [UNVERIFIED on the fetched Windows page], Mac Shift+Cmd+Return or Ctrl+Shift+Return → GRD-FX-032.
  - Show formulas: Ctrl+` → GRD-FX-045.
  - Formula tooltips on or off: Win Ctrl+Alt+P, Mac Ctrl+Option+P → GRD-FX-043.
  - Error Checking menu: Win Alt+Shift+F10 → GRD-FX-045.
- **UI location:** Cell editor, formula bar.
- **Inputs/outputs:** Formula text.
- **Edge cases:** F4 means "repeat" outside formula editing and "cycle reference" inside it.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-FX-001, GRD-FX-044

### GRD-KEY-011 — Calculation
- **User task:** Recalculate when calculation is manual.
- **Behavior:** F9 calculate all open workbooks (Mac also Cmd+=); Shift+F9 active sheet; Win Ctrl+Alt+F9 / Mac Ctrl+Option+F9 full calculation; Win Ctrl+Alt+Shift+F9 / Mac Ctrl+Option+Shift+F9 rebuild dependencies and full calculation → GRD-FX-034. In the cell editor, F9 on a selected sub-expression replaces it with its value [UNVERIFIED on the fetched page].
- **UI location:** Global.
- **Inputs/outputs:** Recalculation.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-FX-034

### GRD-KEY-012 — Data, tables, notes and links
- **User task:** Reach data tools quickly.
- **Behavior:**
  - Create table: Ctrl+T or Ctrl+L (Mac Cmd+T or Ctrl+T) → GRD-TBL-001.
  - Toggle AutoFilter: Mac Cmd+Shift+F or Ctrl+Shift+L; Win Ctrl+Shift+L [UNVERIFIED Win] → GRD-DAT-004.
  - Find: Mac Ctrl+F or Shift+F5; Win Ctrl+F [UNVERIFIED Win] → GRD-DAT-014. Replace: Mac Ctrl+H or Cmd+Shift+H; Win Ctrl+H [UNVERIFIED Win] → GRD-DAT-014.
  - Note: Shift+F2 → GRD-CEL-020. Threaded comment: Win Ctrl+Shift+F2, Mac Cmd+Shift+F2 → GRD-CEL-021.
  - Hyperlink: Ctrl+K (Mac Cmd+K) → GRD-CEL-022.
  - Spelling: F7 → XCT-SPL-001. Thesaurus: Mac Shift+F7 → OUT (no thesaurus in scope) [see GRD-KEY-016].
  - Expand / collapse grouped rows or columns: Shift with mouse wheel over the group → GRD-DAT-017.
- **UI location:** Grid.
- **Inputs/outputs:** Commands.
- **Edge cases:** Ctrl+L creates a table on Windows but defines a name on macOS (reference pages); the product keeps the per-platform meaning.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-TBL-001, GRD-DAT-004, GRD-DAT-014

### GRD-KEY-013 — Charts and objects
- **User task:** Create charts and move between floating objects.
- **Behavior:** Alt+F1 embedded chart of the current range; F11 chart on a new chart sheet → GRD-CHT-001, GRD-SHT-008. Win Ctrl+Alt+5 then Tab cycles floating shapes, Esc returns to the grid → GRD-UI-001. Win Ctrl+6 cycles show objects / hide objects / placeholders [V2] → GRD-UI-001.
- **UI location:** Grid.
- **Inputs/outputs:** Chart objects.
- **Edge cases:** F11 creates a chart sheet, a V1-or-later target (GRD-SHT-008); the binding ships with that feature.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-CHT-001

### GRD-KEY-014 — Ribbon, panes, menus and zoom
- **User task:** Reach any command and switch focus by keyboard.
- **Behavior:**
  - KeyTips: Alt or F10; tabs Alt+H Home, Alt+N Insert, Alt+P Page Layout, Alt+M Formulas, Alt+A Data, Alt+W View, Alt+F File → XCT-ACC-007, GRD-UI-002.
  - Show or hide ribbon: Win Ctrl+F1, Mac Cmd+Option+R → GRD-UI-002.
  - Cycle focus between sheet, ribbon, task pane and zoom/status bar: F6 / Shift+F6 → XCT-ACC-001.
  - Context menu: Shift+F10 or the Menu key → XCT-ACC-001.
  - Zoom in / out: Win Ctrl+Alt+= / Ctrl+Alt+- → GRD-UI-006.
  - Help: F1 (Mac also Cmd+/) → local help (SHL-WIN-005 hosts the About; help content location is an open question).
  - Full screen: Win Ctrl+Shift+F1 → GRD-UI-001 [V2].
- **UI location:** Global.
- **Inputs/outputs:** Focus and view.
- **Edge cases:** Alt alone must not conflict with OS menu activation on Linux desktops [UNVERIFIED].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-UI-002, XCT-ACC-001

### GRD-KEY-015 — Custom key bindings
- **User task:** Change or add shortcuts.
- **Behavior:** A settings page lists commands and their bindings, allows assigning new chords, warns about conflicts, and resets to defaults. Bindings are stored in the portable settings file (SHL-PRT-004).
- **UI location:** Settings › Keyboard.
- **Inputs/outputs:** User binding table.
- **Edge cases:** The reference Windows desktop has no general shortcut customization for Excel [UNVERIFIED]; this is a product extension.
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** GRD-KEY-001, SHL-PRT-004

### GRD-KEY-016 — Shortcuts for excluded features
- **User task:** none (documented so that the keys stay unassigned or are reused deliberately).
- **Behavior:** Not supported: Alt+F8 / Option+F8 macros; Alt+F11 / Option+F11 VBA editor; Cmd+F11 Excel 4.0 macro sheet; Alt+F12 / Option+F12 Power Query editor; Ctrl+F5 / Ctrl+Alt+F5 refresh external data; Ctrl+Q Quick Analysis; Ctrl+Shift+G Workbook Statistics; Ctrl+Option+Cmd+L Smart Lookup; Shift+F7 thesaurus; Power Pivot and Copilot bindings. Pressing them does nothing or shows "not available" [product decision].
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** Ctrl+F5 on Windows also restores the window size of the workbook window in the reference; the product may keep that meaning.
- **OOXML mapping:** none
- **Tier:** OUT (target features are macros, online/external data, add-in services, or out of scope)
- **Depends on:** GRD-KEY-001

## Sources
- https://support.microsoft.com/en-us/accessibility/excel/keyboard-shortcuts-in-excel
