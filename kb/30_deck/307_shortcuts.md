---
id: DCK-KEY
title: Deck keyboard shortcuts
app: deck
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/30_deck/300_ui-layout.md, kb/30_deck/306_slideshow-presenter-view.md, kb/20_page/209_shortcuts.md, kb/10_grid/17_shortcuts.md, kb/40_cross-cutting.md]
sources_count: 2
---

# Deck keyboard shortcuts

Each entry groups related bindings, and every binding names the feature ID it triggers. Conventions follow `kb/10_grid/17_shortcuts.md`:

- "Win" is the reference's Windows binding and "Mac" its macOS binding, with Cmd for the command key.
- Linux uses the Win binding (a product decision; see the open questions).
- A binding ships with its target feature's tier when that tier is later than the entry's tier.

Slide-show bindings come from the reference's "deliver presentations" page; editing bindings come from its "create presentations" page.

### DCK-KEY-001 — Shortcut model and platform mapping
- **User task:** Use familiar keys on every operating system.
- **Behavior:** Deck uses the shared command-table model (GRD-KEY-001). Where the editors differ, Deck keeps the reference's Deck-specific meaning:
  - Ctrl+T opens the Font dialog (Page uses Ctrl+D).
  - Ctrl+D duplicates objects.
  - Ctrl+= is subscript.
- **UI location:** Tooltips, menus, local help page.
- **Inputs/outputs:** Command table.
- **Edge cases:** The Windows table lists Ctrl+D for both "close a presentation" and "duplicate selected objects". Deck binds Ctrl+D to duplicate and closes with Ctrl+W [UNVERIFIED for Windows close; Mac uses Cmd+W].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** GRD-KEY-001

### DCK-KEY-002 — Presentation, file and view commands
- **User task:** Manage presentations and views from the keyboard.
- **Behavior:**
  - Presentation and file:
    - New presentation: Ctrl+N (Mac Cmd+N) → SHL-LCH-002.
    - Open: Ctrl+O (Mac Cmd+O; recent files Cmd+Shift+O) → SHL-LCH-003.
    - Save: Ctrl+S → DCK-IO-002.
    - Save As: Ctrl+Shift+S (Mac Cmd+Shift+S) → DCK-IO-002.
    - Print: Ctrl+P → DCK-IO-009.
    - Close: Mac Cmd+W → SHL-WIN-003.
    - Quit: Ctrl+Q (Mac Cmd+Q) → SHL-WIN-003.
    - Switch presentations: Mac Cmd+~ → SHL-WIN-002.
  - Zoom:
    - Zoom in and out: Ctrl+Plus and Ctrl+Minus → DCK-UI-007.
    - Zoom to fit: Ctrl+Alt+O (Mac Cmd+Option+O) → DCK-UI-007.
    - Zoom dialog: Alt, W, Q → DCK-UI-007.
  - Views and panes:
    - Switch the thumbnail pane and Outline view: Ctrl+Shift+Tab → DCK-UI-004.
    - Cycle panes: F6 and Shift+F6 → DCK-UI-001.
    - Show or hide the Notes pane: Alt, W, P, N → DCK-SLD-012.
    - Ribbon: Ctrl+F1 → DCK-UI-002.
  - Grid and guides: Shift+F9 toggles the grid, Alt+F9 the guides → DCK-OBJ-010.
- **UI location:** Global.
- **Inputs/outputs:** Commands.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** DCK-KEY-001, DCK-IO-002

### DCK-KEY-003 — Slides
- **User task:** Add and organize slides quickly.
- **Behavior:**
  - New slide: Ctrl+M (Mac Cmd+Shift+N) → DCK-SLD-002. Ctrl+Enter in the last placeholder also adds a slide → DCK-SLD-002.
  - Duplicate slide: Ctrl+Shift+D (Mac Cmd+Shift+D) → DCK-SLD-002.
  - Next and previous slide in Normal view: Page Down and Page Up → DCK-UI-001.
  - Reorder slides or sections:
    - Ctrl+Up and Ctrl+Down move them one position → DCK-SLD-003.
    - Ctrl+Shift+Up and Ctrl+Shift+Down move them to the start or end → DCK-SLD-003.
  - Select all slides in the Sorter or thumbnails: Ctrl+A → DCK-UI-003.
  - Layout gallery: Alt, H, L → DCK-SLD-005.
  - Theme gallery: Alt, G, H → DCK-MST-004.
  - Format background: Mac Cmd+Shift+2 → DCK-SLD-011.
- **UI location:** Thumbnail pane; Slide Sorter.
- **Inputs/outputs:** Slide list.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** DCK-SLD-002, DCK-SLD-003

### DCK-KEY-004 — Objects
- **User task:** Select, arrange and duplicate objects.
- **Behavior:**
  - Selecting:
    - Select all objects on a slide: Ctrl+A → DCK-OBJ-009.
    - Tab and Shift+Tab cycle through objects; Ctrl+Alt+5 moves the focus to the first floating shape → DCK-OBJ-009.
    - Enter enters the text of a selected object; Esc selects the object again → DCK-OBJ-001.
  - Copying:
    - Duplicate objects: Ctrl+D or Ctrl+drag (Mac Control+D) → DCK-OBJ-009.
    - Copy and paste formatting: Ctrl+Shift+C and Ctrl+Shift+V (Mac Cmd+Shift+C/V) → DCK-OBJ-007.
    - Paste Special: Ctrl+Alt+V (Mac Cmd+Control+V) → XCT-CLP-004.
  - Order:
    - Send backward and bring forward one position: Ctrl+Shift+[ and Ctrl+Shift+] (Mac Cmd+Option+Shift+B and Cmd+Option+Shift+F) → DCK-OBJ-009.
    - Send to back and bring to front: Mac Cmd+Shift+B and Cmd+Shift+F → DCK-OBJ-009.
  - Groups:
    - Group: Ctrl+G (Mac Cmd+Option+G) → DCK-OBJ-009.
    - Ungroup: Ctrl+Shift+G (Mac Cmd+Option+Shift+G) → DCK-OBJ-009.
    - Regroup: Ctrl+Shift+J (Mac Cmd+Option+J) → DCK-OBJ-009.
  - Rotating, moving and sizing:
    - Rotate 15° clockwise or counter-clockwise: Alt+Right and Alt+Left (Mac Option) → DCK-OBJ-009.
    - Move: arrow keys; resize: Shift+arrows (Mac) → DCK-OBJ-009.
  - Panes and tools:
    - Format pane: Mac Cmd+Shift+1 → DCK-OBJ-007.
    - Selection pane: Alt+F10 → DCK-OBJ-009.
    - Selection pane items: Ctrl+Shift+F and Ctrl+Shift+B move them forward and backward, Ctrl+Shift+S shows or hides them, F2 renames → DCK-OBJ-009.
    - Insert a text box: Alt, N, X → DCK-OBJ-001.
    - Insert a shape: Alt, N, S, H → DCK-OBJ-005.
    - Insert a picture: Alt, N, P, D → DCK-OBJ-008.
    - WordArt: Alt, N, W → PAG-IMG-016.
- **UI location:** Slide pane.
- **Inputs/outputs:** Object edits.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** DCK-OBJ-009

### DCK-KEY-005 — Text editing and formatting
- **User task:** Edit and format slide text.
- **Behavior:**
  - Moving and selecting:
    - By word: Ctrl+Left and Ctrl+Right (Mac Option) → DCK-OBJ-001.
    - By paragraph: Ctrl+Up and Ctrl+Down → DCK-OBJ-001.
    - To the start or end of the text box: Ctrl+Home and Ctrl+End → DCK-OBJ-001.
    - Shift extends any movement → DCK-OBJ-001.
  - Deleting: Ctrl+Backspace deletes the word to the left, Ctrl+Delete the word to the right → DCK-OBJ-001.
  - Paragraph levels and order:
    - Promote and demote: Alt+Shift+Left and Alt+Shift+Right (Mac Cmd+[ and Cmd+]) → DCK-OBJ-001.
    - Move paragraphs: Alt+Shift+Up and Alt+Shift+Down → DCK-OBJ-001.
  - Fonts:
    - Font dialog: Ctrl+T or Ctrl+Shift+F (Mac Cmd+T) → DCK-OBJ-001.
    - Grow or shrink the font: Ctrl+Shift+> and Ctrl+Shift+< → DCK-OBJ-001.
    - Change case: Shift+F3 → PAG-TXT-013.
  - Character formatting:
    - Bold, underline, italic: Ctrl+B, Ctrl+U, Ctrl+I → DCK-OBJ-001.
    - Subscript: Ctrl+= → DCK-OBJ-001.
    - Superscript: Ctrl+Shift+Plus → DCK-OBJ-001.
    - Remove manual character formatting: Ctrl+Space → DCK-OBJ-001.
  - Alignment: Ctrl+E, Ctrl+J, Ctrl+L, Ctrl+R → DCK-OBJ-002.
  - Find and replace: Ctrl+F (Mac Cmd+F), Ctrl+H; Shift+F4 repeats the last find → XCT-FND-001.
  - Insert:
    - Hyperlink: Ctrl+K → DCK-SHW-008.
    - Equation: Alt+= → PAG-REF-014.
    - Comment: Ctrl+Alt+M (Mac Cmd+Shift+M) → DCK-UI-010.
  - Undo and redo: Ctrl+Z and Ctrl+Y → XCT-UND-001.
- **UI location:** Text editing.
- **Inputs/outputs:** Text edits.
- **Edge cases:** Ctrl+= is subscript in Deck but zoom in for the Grid/Page Ctrl+Plus family. On layouts where = and + share a key, the product must resolve this per editor.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** DCK-OBJ-001, DCK-OBJ-002

### DCK-KEY-006 — Tables
- **User task:** Work in slide tables.
- **Behavior:**
  - Tab and Shift+Tab move to the next or previous cell; Tab in the last cell adds a row → DCK-TBC-002.
  - Up and Down move between rows → DCK-TBC-002.
  - Ctrl+Tab inserts a tab character in a cell → DCK-TBC-002.
  - Enter starts a new paragraph → DCK-TBC-002.
- **UI location:** Tables.
- **Inputs/outputs:** Table edits.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** DCK-TBC-002

### DCK-KEY-007 — Animation and media while editing
- **User task:** Copy animations and play media while building slides.
- **Behavior:** Animation Painter copies an animation with Alt+Shift+C and pastes it with Alt+Shift+V (Mac Cmd+Option+Shift+C and Cmd+Option+Shift+V) → DCK-ANI-002. Ctrl+Space plays or pauses selected media (Mac Space) → DCK-OBJ-012.
- **UI location:** Slide pane.
- **Inputs/outputs:** Commands.
- **Edge cases:** Ctrl+Space also removes character formatting when text is being edited. Its meaning depends on the selection.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** DCK-ANI-002, DCK-OBJ-012

### DCK-KEY-008 — Starting and navigating the show
- **User task:** Run the slide show from the keyboard.
- **Behavior:**
  - Start:
    - From the beginning: F5 (Mac Cmd+Shift+Return) → DCK-SHW-001.
    - From the current slide: Shift+F5 (Mac Cmd+Return) → DCK-SHW-001.
    - In Presenter View: Alt+F5 (Mac Option+Return) → DCK-SHW-003.
  - Next: N, Enter, Page Down, Right, Down or Space → DCK-SHW-001.
  - Previous: P, Page Up, Left, Up or Backspace → DCK-SHW-001.
  - Jumps:
    - Type a slide number, then Enter → DCK-SHW-001.
    - Home and End go to the first and last slide → DCK-SHW-001.
    - H shows the next hidden slide → DCK-SLD-008.
    - Ctrl+S opens All Slides → DCK-SHW-001.
  - Black screen: B or Period. White screen: W or Comma → DCK-SHW-004.
  - Hide the pointer and navigation buttons: Ctrl+H → DCK-SHW-005.
  - Context menu: Shift+F10. Shortcut list: F1 → DCK-SHW-001.
  - Hyperlinks: Tab and Shift+Tab cycle hotspots, Enter opens a link → DCK-SHW-008.
  - End: Esc (Mac also Hyphen or Cmd+Period) → DCK-SHW-001.
- **UI location:** Slide show.
- **Inputs/outputs:** Show navigation.
- **Edge cases:** Ctrl+T (show the taskbar) is OS-dependent and not bound on Linux and macOS [product decision].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** DCK-SHW-001

### DCK-KEY-009 — Pointer, ink and rehearsal keys during the show
- **User task:** Annotate and rehearse.
- **Behavior:**
  - Pointer and ink: Ctrl+L laser; Ctrl+P pen; Ctrl+A arrow; Ctrl+E eraser; Ctrl+M show or hide ink; E erases all annotations → DCK-SHW-005.
  - Rehearsal: T sets a new timing, O keeps the original timing, M advances on click, and R re-records narration and timing → DCK-SHW-010.
- **UI location:** Slide show.
- **Inputs/outputs:** Annotations; timings.
- **Edge cases:** Ctrl+P prints when editing but switches to the pen in the show. The meaning depends on the mode.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** DCK-SHW-005

### DCK-KEY-010 — Media keys during the show
- **User task:** Control media while presenting.
- **Behavior:**
  - Play or pause: Alt+P or Ctrl+Space. Stop: Alt+Q.
  - Bookmarks: Alt+End and Alt+Home go to the next and previous bookmark.
  - Volume: Alt+Up and Alt+Down change it; Alt+U mutes.
  - Seek: Alt+Shift+Page Down and Alt+Shift+Page Up move 3 seconds; Alt+Shift+Right and Alt+Shift+Left move 0.25 seconds and pause.

  All map to DCK-SHW-007.
- **UI location:** Slide show.
- **Inputs/outputs:** Playback state.
- **Edge cases:** Alt+Q also reads the next step in Presenter View with a screen reader. Focus decides which meaning applies.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** DCK-SHW-007

### DCK-KEY-011 — Presenter View keys
- **User task:** Operate Presenter View from the keyboard.
- **Behavior:**
  - Navigation: F6 cycles regions and Tab cycles tools → DCK-SHW-003.
  - Notes: Ctrl+Up and Ctrl+Down scroll a line; Ctrl+Page Up and Ctrl+Page Down scroll a screen → DCK-SHW-003.
  - Screen reader: Alt+A and Alt+Z read the next and previous notes line, Alt+W reads the elapsed time, and Alt+Q reads the next step → DCK-SHW-003, XCT-ACC-002.
  - Esc closes Presenter View → DCK-SHW-003.
- **UI location:** Presenter View.
- **Inputs/outputs:** Commands.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** DCK-SHW-003

### DCK-KEY-012 — Shortcuts for excluded features
- **User task:** none. These bindings are documented so that they stay unassigned or are reused deliberately.
- **Behavior:** Not supported:
  - Copilot rewrite: Shift+F8.
  - Cameo camera switch: Alt+X during the show.
  - Draw tab: Alt, J, I.
  - Recording tab: Alt, E.
  - Template gallery: Mac Cmd+Shift+P, which opens online templates.
  - Help tab: Alt, Y, 2.
  - Editing an embedded OLE object from other programs through the context menu.
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** OUT (target features are online, AI, camera or ink features, or OLE activation, which are OUT in their own entries)
- **Depends on:** DCK-KEY-001

## Sources
- https://support.microsoft.com/en-us/office/use-keyboard-shortcuts-to-create-powerpoint-presentations-ebb3d20e-dcd4-444f-a38e-bb5c5ed180f4
- https://support.microsoft.com/en-us/office/use-keyboard-shortcuts-to-deliver-powerpoint-presentations-1524ffce-bd2a-45f4-9a7f-f18b992b93a0
