---
id: PAG-KEY
title: Page keyboard shortcuts
app: page
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/20_page/200_ui-layout.md, kb/20_page/201_text-and-paragraph.md, kb/20_page/207_references.md, kb/10_grid/17_shortcuts.md, kb/40_cross-cutting.md]
sources_count: 1
---

# Page keyboard shortcuts

Each entry groups related bindings, and every binding names the feature ID it triggers. Conventions are the same as `kb/10_grid/17_shortcuts.md`:

- "Win" is the reference's Windows binding and "Mac" its macOS binding, with Cmd written for the command key. "—" means the macOS page lists none.
- Linux uses the Win binding (a product decision; see the open questions).
- A binding ships with its target feature's tier when that tier is later than the entry's tier.

### PAG-KEY-001 — Shortcut model and platform mapping
- **User task:** Use familiar keys on every operating system.
- **Behavior:** Page uses the same command-table model as Grid (GRD-KEY-001). Where Grid and Page bindings differ (for example Ctrl+L is "create table" in Grid but "align left" in Page, and Ctrl+0 is "hide columns" in Grid but "100% zoom" in Page), each editor keeps the reference's meaning.
- **UI location:** Tooltips, menus, local help page.
- **Inputs/outputs:** Command table.
- **Edge cases:** Several Windows bindings use Ctrl+Alt, which some keyboard layouts treat as AltGr. Characters typed with AltGr take precedence [product decision; see the open questions].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-KEY-001

### PAG-KEY-002 — File, window and view
- **User task:** Manage documents and views from the keyboard.
- **Behavior:**
  - New, open, save and close:
    - New: Ctrl+N → SHL-LCH-002.
    - Open: Ctrl+O, or Ctrl+F12 → SHL-LCH-003.
    - Save: Ctrl+S, or Shift+F12 → PAG-IO-002.
    - Save As: F12 (Mac Cmd+Shift+S) → PAG-IO-002.
    - Close: Ctrl+W or Ctrl+F4 (Mac Cmd+F4) → SHL-WIN-003.
  - Printing:
    - Print: Ctrl+P (Mac Cmd+P) → XCT-PRN-001.
    - Print preview: Ctrl+Alt+I → XCT-PRN-001.
  - Views:
    - Print Layout: Ctrl+Alt+P → PAG-UI-003.
    - Outline: Ctrl+Alt+O → PAG-UI-004.
    - Draft: Ctrl+Alt+N → PAG-UI-004.
    - Read Mode: Alt, W, F; Esc exits → PAG-UI-005.
  - Window and zoom:
    - Split window: Ctrl+Alt+S; remove split: Alt+Shift+C or Ctrl+Alt+S → PAG-UI-010.
    - Zoom: Ctrl+Plus, Ctrl+Minus, Ctrl+0 and Ctrl+wheel (Mac Cmd) → PAG-UI-009.
    - Ribbon: Mac Cmd+Option+R expands or minimizes it → PAG-UI-002.
    - Switch window: Mac Cmd+` and Cmd+Shift+` → SHL-WIN-002.
- **UI location:** Global.
- **Inputs/outputs:** Commands.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-KEY-001, PAG-IO-002, PAG-UI-003

### PAG-KEY-003 — Moving the insertion point
- **User task:** Navigate text quickly.
- **Behavior:**
  - By word: Ctrl+Left and Ctrl+Right (Mac Option+Left and Option+Right) → PAG-TXT-002.
  - By paragraph: Ctrl+Up and Ctrl+Down (Mac Cmd+Up and Cmd+Down) → PAG-TXT-002.
  - Line start or end: Home and End → PAG-TXT-002.
  - Document start or end: Ctrl+Home and Ctrl+End → PAG-TXT-002.
  - Screens and pages:
    - Page Up and Page Down scroll one screen → PAG-TXT-002.
    - Ctrl+Alt+Page Up and Ctrl+Alt+Page Down move to the top or bottom of the screen → PAG-TXT-002.
    - Ctrl+Page Up and Ctrl+Page Down move to the previous or next page → PAG-TXT-002.
  - Go To: Ctrl+G or F5 (Mac Cmd+Option+G) → PAG-TXT-002.
  - Last edit locations:
    - Shift+F5 returns to the previous edit position, including on reopen → PAG-TXT-002.
    - Ctrl+Alt+Z cycles through the last four edit locations → PAG-TXT-002.
  - Floating shapes: Ctrl+Alt+5, then Tab, cycles through them; Esc returns → PAG-IMG-015.
- **UI location:** Document canvas.
- **Inputs/outputs:** Insertion point.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-TXT-002

### PAG-KEY-004 — Selecting
- **User task:** Select text from the keyboard.
- **Behavior:**
  - Basic extension:
    - Shift+Arrow extends by character or line → PAG-TXT-002.
    - Ctrl+Shift+Left and Ctrl+Shift+Right extend by word (Mac Shift+Option+Left and Shift+Option+Right) → PAG-TXT-002.
    - Shift+Home and Shift+End extend to the line start or end → PAG-TXT-002.
    - Ctrl+Shift+Up and Ctrl+Shift+Down extend to the paragraph start or end → PAG-TXT-002.
    - Ctrl+Shift+Home and Ctrl+Shift+End extend to the document start or end → PAG-TXT-002.
    - Shift+Page Up and Shift+Page Down extend by a screen → PAG-TXT-002.
    - Ctrl+A selects all → PAG-TXT-002.
  - Extend mode:
    - F8 starts extend mode; pressing it repeatedly grows the selection to word, sentence, paragraph, section and document → PAG-TXT-002.
    - Shift+F8 reduces the selection → PAG-TXT-002.
    - Esc stops extend mode → PAG-TXT-002.
  - Block selection: Ctrl+Shift+F8, then arrows, selects a vertical block → PAG-TXT-002 [V2].
- **UI location:** Document canvas.
- **Inputs/outputs:** Selection.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-TXT-002

### PAG-KEY-005 — Editing and clipboard
- **User task:** Edit and move content.
- **Behavior:**
  - Undo and redo:
    - Undo: Ctrl+Z (Mac Cmd+Z) → XCT-UND-001.
    - Redo, or repeat: Ctrl+Y (Mac Cmd+Y), or F4 → XCT-UND-001, XCT-UND-003.
  - Cut, copy and paste:
    - Cut, copy, paste: Ctrl+X, Ctrl+C, Ctrl+V (Mac Cmd) → XCT-CLP-001.
    - Paste text only: Ctrl+Shift+V (Mac Cmd+Shift+V) → XCT-CLP-004.
    - Paste Special: Mac Cmd+Control+V; Win — [UNVERIFIED] → XCT-CLP-004.
  - Deleting by word: Ctrl+Backspace deletes the word to the left, Ctrl+Delete the word to the right → PAG-TXT-001.
  - Move and copy without the clipboard: F2 (move) or Shift+F2 (copy), then place the cursor and press Enter → PAG-TXT-001 [V2].
  - Formatting clipboard: Ctrl+Alt+C copies formatting and Ctrl+Alt+V pastes it (Mac Cmd+Option+C and Cmd+Option+V) → PAG-TXT-016.
  - Find and Replace:
    - Find: Ctrl+F (Mac Cmd+F) → PAG-TXT-005.
    - Replace: Ctrl+H (Mac Control+H) → PAG-TXT-005.
    - Shift+F4 repeats the last Find or Go To → PAG-TXT-005.
  - Hyperlink: Ctrl+K → PAG-REF-009.
  - Copy previous section's header or footer: Alt+Shift+R → PAG-LAY-010.
- **UI location:** Global.
- **Inputs/outputs:** Edits.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-UND-001, XCT-CLP-001

### PAG-KEY-006 — Character formatting
- **User task:** Format characters quickly.
- **Behavior:**
  - Basic styles:
    - Bold, italic, underline: Ctrl+B, Ctrl+I, Ctrl+U (Mac Cmd) → PAG-TXT-008.
    - Word underline: Ctrl+Shift+W → PAG-TXT-008.
    - Double underline: Ctrl+Shift+D → PAG-TXT-008.
    - Strikethrough: Mac Cmd+Shift+X → PAG-TXT-009.
  - Effects:
    - Subscript: Ctrl+Shift+Minus [UNVERIFIED: Word has long used Ctrl+= for subscript; the page lists Ctrl+Shift+Minus] → PAG-TXT-009.
    - Superscript: Ctrl+Shift+Plus → PAG-TXT-009.
    - Small caps: Ctrl+Shift+K → PAG-TXT-011.
    - All caps: Ctrl+Shift+A → PAG-TXT-011.
    - Hidden: Ctrl+Shift+H → PAG-TXT-011.
  - Font and size:
    - Font dialog: Ctrl+D or Ctrl+Shift+F (Mac Cmd+D) → PAG-TXT-014.
    - Grow and shrink one size step: Ctrl+Shift+> and Ctrl+Shift+< → PAG-TXT-007.
    - Grow and shrink by 1 point: Ctrl+] and Ctrl+[ → PAG-TXT-007.
    - Symbol font: Ctrl+Shift+Q → PAG-TXT-004.
  - Case and clearing:
    - Change case: Shift+F3 → PAG-TXT-013.
    - Remove manual character formatting: Ctrl+Space → PAG-TXT-016.
  - Reveal Formatting pane: Shift+F1 → PAG-STY-011.
- **UI location:** Global.
- **Inputs/outputs:** Run properties.
- **Edge cases:** Ctrl+Space conflicts with Chinese IME switching on some systems. The reference lists Ctrl+Space for both; the IME takes precedence when active.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-TXT-008, PAG-TXT-014

### PAG-KEY-007 — Paragraph formatting and styles
- **User task:** Format paragraphs and apply styles quickly.
- **Behavior:**
  - Alignment: Ctrl+L, Ctrl+E, Ctrl+R, Ctrl+J (Mac Cmd) → PAG-PAR-001.
  - Indents:
    - Ctrl+M and Ctrl+Shift+M increase or decrease the indent → PAG-PAR-002.
    - Ctrl+T and Ctrl+Shift+T add or remove a hanging indent → PAG-PAR-002.
  - Line spacing: Ctrl+1, Ctrl+5, Ctrl+2 for single, 1.5 and double → PAG-PAR-004.
  - Remove paragraph formatting: Ctrl+Q → PAG-TXT-016.
  - Styles:
    - Normal: Ctrl+Shift+N → PAG-STY-004.
    - Heading 1–3: Ctrl+Alt+1, 2, 3 (Mac Cmd+Option+1, 2, 3) → PAG-STY-004.
    - Apply Styles box: Ctrl+Shift+S → PAG-STY-004.
    - Styles pane: Ctrl+Alt+Shift+S → PAG-STY-009.
  - Bulleted list: Ctrl+Shift+L → PAG-LST-001.
  - AutoFormat: Ctrl+Alt+K → XCT-SPL-002.
  - Show/hide formatting marks: Ctrl+Shift+8 → PAG-TXT-003.
- **UI location:** Global.
- **Inputs/outputs:** Paragraph properties.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-PAR-001, PAG-STY-004

### PAG-KEY-008 — Breaks and special characters
- **User task:** Insert breaks and characters not on the keyboard.
- **Behavior:**
  - Breaks:
    - Line break: Shift+Enter → PAG-TXT-001.
    - Page break: Ctrl+Enter (Mac Cmd+Return) → PAG-LAY-002.
    - Column break: Ctrl+Shift+Enter (Mac Cmd+Shift+Return) → PAG-LAY-002.
  - Dashes and hyphens:
    - Em dash: Ctrl+Alt+keypad Minus → PAG-TXT-004.
    - En dash: Ctrl+keypad Minus → PAG-TXT-004.
    - Optional hyphen: Ctrl+Alt+Minus (Mac Cmd+Option+Minus) → PAG-TXT-004.
    - Nonbreaking hyphen: Shift+Alt+Minus → PAG-TXT-004.
  - Spaces and symbols:
    - Nonbreaking space: Ctrl+Shift+Space (Mac Option+Space) → PAG-TXT-004.
    - © by typing "(c)" through AutoCorrect → XCT-SPL-002.
    - ® Ctrl+Alt+R (Mac Option+R) → PAG-TXT-004.
    - ™ Ctrl+Alt+T (Mac Option+2) → PAG-TXT-004.
    - Ellipsis Ctrl+Alt+Period → PAG-TXT-004.
  - Character codes: type the Unicode hex code, then Alt+X, or hold Alt and type the decimal ANSI code → PAG-TXT-004.
  - Accented letters: Ctrl+` then a letter (grave), Ctrl+' (acute), Ctrl+Shift+^ (circumflex), Ctrl+Shift+~ (tilde), Ctrl+Shift+: (umlaut), Ctrl+Shift+@ (å), Ctrl+Shift+& (æ, œ, ß), Ctrl+, (ç), Ctrl+/ (ø), Ctrl+Alt+Shift+? (¿), Ctrl+Alt+Shift+! (¡) → PAG-TXT-004 [V1].
- **UI location:** Document canvas.
- **Inputs/outputs:** Characters.
- **Edge cases:** Keypad-only bindings are unavailable on keyboards without a numeric keypad. The Symbol dialog is the fallback.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-TXT-001, PAG-LAY-002

### PAG-KEY-009 — Tables
- **User task:** Work in tables from the keyboard.
- **Behavior:**
  - Moving between cells:
    - Tab and Shift+Tab move to the next or previous cell → PAG-TBL-002.
    - Tab in the last cell adds a row → PAG-TBL-003.
    - Alt+Home and Alt+End move to the first or last cell of the row (Mac Control+Home and Control+End) → PAG-TBL-002.
    - Alt+Page Up and Alt+Page Down move to the first or last cell of the column (Mac Control+Page Up and Control+Page Down) → PAG-TBL-002.
  - Rows:
    - Alt+Shift+Up and Alt+Shift+Down move rows → PAG-TBL-002.
    - Mac Cmd+Control+I inserts a row → PAG-TBL-003.
  - Selection:
    - Shift+Arrow extends the selection → PAG-TBL-002.
    - Alt+keypad 5 selects the table → PAG-TBL-002.
  - Characters in cells: Ctrl+Tab inserts a tab character (Mac Option+Tab), and Enter inserts a paragraph → PAG-TBL-002.
  - Column resizing: dragging a column boundary with Shift, Ctrl or Ctrl+Shift selects one of the resize behaviors → PAG-TBL-005.
- **UI location:** Tables.
- **Inputs/outputs:** Table edits.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-TBL-002

### PAG-KEY-010 — Fields, references and notes
- **User task:** Work with fields and references.
- **Behavior:**
  - Field handling:
    - Insert an empty field: Ctrl+F9 (Mac Cmd+F9) → PAG-REF-001.
    - Update: F9 → PAG-REF-001.
    - Toggle field codes: Shift+F9 for the selected field; Alt+F9 for all fields (Mac Option+F9) → PAG-REF-001.
    - Lock and unlock: Ctrl+F11 and Ctrl+Shift+F11 (Mac Cmd+F11 and Cmd+Shift+F11) → PAG-REF-001.
    - Unlink: Ctrl+Shift+F9 → PAG-REF-001.
    - Next and previous field: F11 and Shift+F11 → PAG-REF-001.
  - Specific fields:
    - DATE: Alt+Shift+D (Mac Control+Shift+D) → PAG-REF-001.
    - TIME: Alt+Shift+T (Mac Control+Shift+T) → PAG-REF-001.
    - PAGE: Alt+Shift+P (Mac Control+Shift+P) → PAG-LAY-011.
    - LISTNUM: Ctrl+Alt+L (Mac Cmd+Option+Shift+L) → PAG-LST-009.
    - Merge field: Alt+Shift+F → PAG-REF-016.
  - Marking entries:
    - Table of contents entry: Alt+Shift+O → PAG-REF-003.
    - Index entry: Alt+Shift+X → PAG-REF-011.
    - Table of authorities citation: Alt+Shift+I → PAG-REF-012.
  - Notes:
    - Footnote: Ctrl+Alt+F (Mac Cmd+Option+F) → PAG-REF-004.
    - Endnote: Ctrl+Alt+D (Mac Cmd+Option+E) → PAG-REF-004.
    - Next and previous footnote: Alt+Shift+> and Alt+Shift+< → PAG-REF-004.
  - Bookmark dialog: Ctrl+Shift+F5 → PAG-REF-008.
- **UI location:** Global.
- **Inputs/outputs:** Fields.
- **Edge cases:** Alt+Shift+F9 runs GOTOBUTTON or MACROBUTTON. It is bound to GOTOBUTTON only; MACROBUTTON is OUT (PAG-KEY-013).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-REF-001

### PAG-KEY-011 — Review and proofing
- **User task:** Review documents from the keyboard.
- **Behavior:**
  - Comments and tracking:
    - New comment: Ctrl+Alt+M (Mac Cmd+Option+A) → PAG-REV-001.
    - Track changes on or off: Ctrl+Shift+E (Mac Cmd+Shift+E) → PAG-REV-002.
    - Close the Reviewing Pane: Alt+Shift+C → PAG-REV-003.
  - Proofing:
    - Spelling: F7 (Mac Cmd+Option+L) → PAG-REV-010.
    - Next spelling error: Mac Option+F7 → PAG-REV-010.
    - Language dialog: Alt, R, U, L → PAG-TXT-006.
- **UI location:** Global.
- **Inputs/outputs:** Commands.
- **Edge cases:** Alt+Shift+C both closes the Reviewing Pane and removes a window split. Its meaning depends on context.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-REV-001, PAG-REV-002

### PAG-KEY-012 — Outline view
- **User task:** Reorganize headings in Outline view.
- **Behavior:**
  - Promote and demote:
    - Promote: Alt+Shift+Left (Mac Control+Shift+Left) → PAG-UI-004.
    - Demote: Alt+Shift+Right (Mac Control+Shift+Right) → PAG-UI-004.
    - Demote to body text: Ctrl+Shift+N → PAG-UI-004.
  - Move paragraphs: Alt+Shift+Up and Alt+Shift+Down → PAG-UI-004.
  - Expand and collapse:
    - Expand: Alt+Shift+Plus → PAG-UI-004.
    - Collapse: Mac Control+Shift+Minus; on Windows the page lists Alt+Shift+Plus for both actions [UNVERIFIED collapse key] → PAG-UI-004.
    - Expand or collapse all: Alt+Shift+A → PAG-UI-004.
  - Display:
    - First line only: Alt+Shift+L → PAG-UI-004.
    - Show heading level n: Alt+Shift+n → PAG-UI-004.
    - Show or hide character formatting: keypad / → PAG-UI-004.
- **UI location:** Outline view.
- **Inputs/outputs:** Outline edits.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** PAG-UI-004

### PAG-KEY-013 — Shortcuts for excluded or unspecified features
- **User task:** none. These bindings are documented so that they stay unassigned or are reused deliberately.
- **Behavior:** Not supported:
  - Spike: Ctrl+F3 and Ctrl+Shift+F3.
  - AutoText: Alt+F3, and inserting AutoText by typing.
  - Office Clipboard pane: Alt, H, F, O. The product's own multi-item clipboard is XCT-CLP-005.
  - Insert Object (OLE): Alt, N, J, J.
  - SmartArt: Alt, N, M.
  - Drawing mode: Mac Cmd+Control+Z.
  - MACROBUTTON through Alt+Shift+F9.
  - Dictionary: Mac Option+Shift+F7.
  - Thesaurus: Shift+F7 (no thesaurus data is in scope).
  - Copilot and online help.

  WordArt (Alt, N, W) is supported in V2 (PAG-IMG-016).
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** IME switching keys (Alt+`, Right Alt, Ctrl+Space) belong to the operating system (XCT-LOC-007).
- **OOXML mapping:** none
- **Tier:** OUT (Spike and AutoText are legacy features not specified; OLE, SmartArt, ink, macros and online features are OUT in their own entries)
- **Depends on:** PAG-KEY-001

## Sources
- https://support.microsoft.com/en-us/accessibility/word/keyboard-shortcuts-in-word
