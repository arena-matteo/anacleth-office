---
id: PAG-UI
title: Page screen layout
app: page
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/20_page/201_text-and-paragraph.md, kb/20_page/202_styles.md, kb/20_page/208_review.md, kb/20_page/209_shortcuts.md, kb/40_cross-cutting.md]
sources_count: 15
---

# Page screen layout

This file describes the regions of the Page window, its views and panes, and the main dialogs. Wireframes are schematic, drawn from scratch, and show placement only, not the reference's artwork. [MVP] marks parts required in the first release; other marks follow the tier of the linked feature.

### PAG-UI-001 — Main window
- **User task:** Write and see the document as it will print.
- **Behavior:** From top to bottom:
  - Title bar with the Quick Access Toolbar and the document name (with "Compatibility Mode" when applicable, PAG-IO-004).
  - Ribbon (PAG-UI-002).
  - Horizontal ruler (PAG-UI-007, optional).
  - Document canvas, with the vertical ruler at its left and an optional Navigation pane (PAG-UI-006) docked on the left.
  - Task panes (Styles, Comments, Selection, Reveal Formatting) docked on the right.
  - Status bar (PAG-UI-008).

  F6 and Shift+F6 cycle focus between the document, the ribbon, panes and the status bar.
- **UI location:** Whole window.
- **Inputs/outputs:** View state per document (view, zoom, pane visibility), stored in user settings rather than the file [product decision].
- **Edge cases:** At narrow window widths, panes collapse into toggles.
- **OOXML mapping:** `w:settings/w:view` and `w:zoom` [UNVERIFIED usage] are read and written.
- **Tier:** MVP
- **Depends on:** SHL-WIN-001, XCT-ACC-001

#### Wireframe: Page main window

```text
+--------------------------------------------------------------------------------+
| [QAT: Save Undo Redo]          Report.docx - Page                     [_][#][X] | [MVP]
+--------------------------------------------------------------------------------+
| File | Home | Insert | Design | Layout | References | Mailings | Review | View   | [MVP] (Mailings [V2])
| [ ribbon groups for the selected tab ................................. ] [^]     |
+--------------------------------------------------------------------------------+
|       |  . . 1 . . 2 . . 3 . . 4 . . 5 . . 6 . .  (horizontal ruler)  |         | ruler [V1]
+-------+----------------------------------------------------------------+---------+
| Navig.|  +--------------------------------------------------------+    | Styles  | Navigation [MVP]
| [srch]|  |                                                        |    | pane    | Panes [MVP]
| Head- |  |   1  Introduction                                      |    | Normal  |
| ings  |  |   Lorem text of the document body ...                  |    | Head 1  |
| > 1   |  |                                                        |    | Head 2  |
|   1.1 |  |                    (page as printed)                   |    |  ...    |
| > 2   |  +--------------------------------------------------------+    |         |
+-------+----------------------------------------------------------------+---------+
| Page 1 of 4 | 1,250 words | English (UK) | Track Changes: Off | [P][R][W] -[==]+ | [MVP]
+--------------------------------------------------------------------------------+
```

### PAG-UI-002 — Ribbon
- **User task:** Find commands grouped by task.
- **Behavior:**
  - Tabs: File (backstage), Home, Insert, Design, Layout, References, Mailings (V2, PAG-REF-016), Review, View.
  - Contextual tabs appear for the selection: Table Design, Table Layout, Picture Format, Shape Format, Header & Footer, Equation.
  - KeyTips: Alt, then H, N, G, P, S, M, R or W, reach the tabs (XCT-ACC-007).
  - Ribbon display options: Always show Ribbon, Show tabs only, Full-screen mode. Ctrl+F1 toggles the ribbon [UNVERIFIED for Page; documented for Grid].
  - Tabs that are not offered: Draw (ink OUT), Help (help is local, under File), and Developer (V2, content controls only, PAG-REF-015).
- **UI location:** Top of window.
- **Inputs/outputs:** Commands.
- **Edge cases:** At narrow widths, groups collapse into single buttons. KeyTips ship with XCT-ACC-007 (V1).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-UI-001

#### Wireframe: Page ribbon (Home tab)

```text
+-----------------------------------------------------------------------------------------+
| File | [Home] | Insert | Design | Layout | References | Mailings | Review | View          | [MVP]
+----------+------------------------------+---------------------------+-------------------+
| Paste    | [Font      v] [11 v] A^ Av Aa| [*=] [1=] [a=] <- -> Sort ¶| [Normal][No Spac.]| 
| Cut Copy | B I U ab x2 x^  [A]  [hl] [A]| [=L][=C][=R][=J] [1.0v] [fill][brd]| [Head 1][Head 2] v|
| FmtPaint |                              |                           |                   |
+- Clipboard [>] ---- Font [>] ----------- Paragraph [>] ------------- Styles [>] ---------+
| Find v  Replace  Select v                                                                |
+-------------------------------- Editing -------------------------------------------------+
  [MVP]: Clipboard, Font, Paragraph (bullets, numbering, align, indent, spacing,
         show/hide ¶, borders), Styles gallery + launcher, Editing
  [V1]:  Multilevel list button, Sort, Change Case (Aa), shading/border variants
  [>] = dialog launcher: Font dialog (PAG-TXT-014), Paragraph dialog (PAG-UI-012),
        Styles pane (PAG-UI-013)
```

### PAG-UI-003 — Print Layout view
- **User task:** Edit while seeing pages exactly as they will print.
- **Behavior:** This is the default view. It shows pages with margins, headers, footers, footnotes, floating objects and page gaps; the white space between pages can be hidden by double-clicking it [UNVERIFIED]. Ctrl+Alt+P switches to it.
- **UI location:** View › Views › Print Layout; status bar view buttons.
- **Inputs/outputs:** View mode.
- **Edge cases:** Balloons for comments and revisions appear in this view (PAG-REV-003).
- **OOXML mapping:** `w:settings/w:view` [UNVERIFIED].
- **Tier:** MVP
- **Depends on:** PAG-UI-001

### PAG-UI-004 — Draft and Outline views
- **User task:** Focus on text, or reorganize a document by its headings.
- **Behavior:** Draft (Ctrl+Alt+N) shows continuous text without page layout, headers or floating objects. Outline (Ctrl+Alt+O) shows the document as a hierarchy of headings. Paragraphs can be promoted, demoted and moved up or down with their subordinate text, and the view can show a chosen number of levels.
- **UI location:** View › Views; Outlining tab in Outline view.
- **Inputs/outputs:** View mode; outline edits change heading styles or levels.
- **Edge cases:** Master and subdocuments are OUT (legacy feature).
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** PAG-PAR-010, PAG-STY-003

### PAG-UI-005 — Read Mode, Web Layout and Focus
- **User task:** Read comfortably on screen.
- **Behavior:** Read Mode (Alt, W, F) shows pages side by side, browsed with Left and Right arrows; Esc leaves it. Web Layout shows the document as a web page, without page breaks. Focus mode hides the user interface. Immersive Reader and Read Aloud are OUT, because they depend on speech and learning-tools services.
- **UI location:** View › Views; View › Immersive.
- **Inputs/outputs:** View mode.
- **Edge cases:** Editing is limited in Read Mode.
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** PAG-UI-003

### PAG-UI-006 — Navigation pane
- **User task:** Jump around a long document and search it.
- **Behavior:** Three tabs:
  - Headings: an outline tree. Click a heading to jump to it; drag it to move the whole section; collapse and expand branches.
  - Pages: thumbnails (V1).
  - Results: search matches in context (PAG-TXT-005).

  The search box sits at the top, and Ctrl+F opens the pane with the focus in it.
- **UI location:** View › Show › Navigation Pane; Ctrl+F.
- **Inputs/outputs:** Navigation.
- **Edge cases:** Paragraphs with an outline level, not only heading styles, appear in Headings. Direct outline levels on non-heading paragraphs (PAG-PAR-010) appear once that V1 feature ships.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-STY-003, PAG-TXT-005

### PAG-UI-007 — Rulers
- **User task:** See and adjust margins, indents and tab stops with the mouse.
- **Behavior:** View › Ruler shows the horizontal and vertical rulers. Drag the indent markers (first line, hanging, left, right), the margin boundaries and the table column markers. A tab selector at the left cycles tab types (left, center, right, decimal, bar) and indent markers; clicking the ruler adds a tab stop, and dragging one off the ruler removes it.
- **UI location:** View › Show › Ruler.
- **Inputs/outputs:** Paragraph and section edits.
- **Edge cases:** Alt while dragging shows exact measurements [UNVERIFIED for rulers; documented for table columns].
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** PAG-PAR-002, PAG-PAR-006

### PAG-UI-008 — Status bar
- **User task:** See where you are and quick document facts.
- **Behavior:** Shows page X of Y, word count (PAG-REV-011), the text language, the track changes state, the view buttons and the zoom slider with percentage. Right-clicking it customizes the items shown; a check mark marks each shown item.
- **UI location:** Bottom of window.
- **Inputs/outputs:** Display; customization stored in user settings.
- **Edge cases:** Signatures, permissions and upload status items are not offered (offline).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-UI-001

### PAG-UI-009 — Zoom
- **User task:** Enlarge or shrink the on-screen view.
- **Behavior:** Zoom slider, Ctrl+mouse wheel, Ctrl+Plus and Ctrl+Minus (Mac Cmd), and Ctrl+0 to return to 100%. View › Zoom offers a Zoom dialog, 100%, One Page, Multiple Pages and Page Width.
- **UI location:** Status bar; View › Zoom.
- **Inputs/outputs:** Zoom level.
- **Edge cases:** Zoom does not affect printing or layout.
- **OOXML mapping:** `w:settings/w:zoom` (`@w:percent`) [UNVERIFIED].
- **Tier:** MVP
- **Depends on:** XCT-ACC-004

### PAG-UI-010 — Window commands
- **User task:** Compare parts of documents or several documents.
- **Behavior:** New Window opens another window on the same document. Arrange All tiles the windows. Split divides the window into two panes. View Side by Side with Synchronous Scrolling compares two documents. Switch Windows lists open documents (SHL-WIN-002).
- **UI location:** View › Window.
- **Inputs/outputs:** Windows.
- **Edge cases:** Edits in one window appear in the others immediately.
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** SHL-WIN-002

### PAG-UI-011 — Mini toolbar and context menus
- **User task:** Format quickly near the selection.
- **Behavior:** Selecting text shows a mini toolbar (font, size, bold, italic, underline, color, highlight, bullets, styles, comment). Right-clicking shows context menus specific to text, tables, pictures, fields, list numbers, spelling errors and revisions. Shift+F10 opens the context menu from the keyboard.
- **UI location:** Near the pointer or selection.
- **Inputs/outputs:** Commands.
- **Edge cases:** The mini toolbar can be turned off in settings.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** PAG-UI-001

### PAG-UI-012 — Paragraph dialog layout
- **User task:** Set all paragraph properties with a preview.
- **Behavior:** Layout of the dialog whose behavior is defined in PAG-PAR-009. The Indents and Spacing tab is shown below. The Line and Page Breaks tab holds the pagination options (PAG-PAR-005) and the formatting exceptions.
- **UI location:** Home or Layout › Paragraph › dialog launcher.
- **Inputs/outputs:** See PAG-PAR-009.
- **Edge cases:** none
- **OOXML mapping:** See PAG-PAR-009.
- **Tier:** MVP
- **Depends on:** PAG-PAR-009

#### Wireframe: Paragraph dialog

```text
+----------------------------- Paragraph ------------------------------+
| [Indents and Spacing] | Line and Page Breaks                         | [MVP]
+----------------------------------------------------------------------+
| General                                                              |
|   Alignment:     [ Left        v ]   Outline level: [ Body Text  v ] | [MVP] / outline [V1]
|                                      [ ] Collapsed by default        | [V1]
| Indentation                                                          |
|   Left:  [ 0 cm  ^v]                 Special:     By:                | [MVP]
|   Right: [ 0 cm  ^v]                 [ First line v] [1.25 cm ^v]    |
|   [ ] Mirror indents                                                 | [V2]
| Spacing                                                              |
|   Before: [ 0 pt ^v]                 Line spacing:  At:              | [MVP]
|   After:  [ 8 pt ^v]                 [ Multiple  v] [1.08     ^v]    |
|   [ ] Don't add space between paragraphs of the same style           | [MVP]
| Preview                                                              |
|   +--------------------------------------------------------------+   |
|   | (sample paragraph rendering)                                 |   |
|   +--------------------------------------------------------------+   |
| [Tabs...] [Set As Default]                    [ OK ]  [ Cancel ]     | [MVP]
+----------------------------------------------------------------------+
  Line and Page Breaks tab: Pagination [MVP]; Suppress line numbers [V2];
  Don't hyphenate [V2]
```

### PAG-UI-013 — Styles pane layout
- **User task:** See and manage all styles beside the document.
- **Behavior:** Layout of the pane whose behavior is defined in PAG-STY-009. It is docked on the right, and its list shows a type mark for each style. Hovering over a style shows a drop-down with Update, Modify, Select All and Delete.
- **UI location:** Home › Styles launcher; Ctrl+Alt+Shift+S.
- **Inputs/outputs:** See PAG-STY-009.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-STY-009

#### Wireframe: Styles pane

```text
+-------------- Styles ------------- [x] +
| Clear All                              | [MVP]
| Normal                             ¶   | [MVP]
| No Spacing                         ¶   |
| Heading 1                         ¶a   |   (¶ paragraph, a character,
| Heading 2                         ¶a   |    ¶a linked)
| Title                             ¶a   |
| Subtle Emphasis                    a   |
| Strong                             a   |
| Quote                             ¶a   |
| [Heading 1 hovered ............. v ]   |  -> Update to Match Selection [V1]
|                                        |     Modify... [MVP]
|                                        |     Select All N Instances [V1]
|                                        |     Delete [MVP]
+----------------------------------------+
| [ ] Show Preview                       | [V1]
| [ ] Disable Linked Styles              | [V2]
| [A+] New Style  [A?] Inspector  [A/]   |  New [V1], Style Inspector [V2],
|                       Manage   Options |  Manage Styles [V2], Options [V1]
+----------------------------------------+
```

## Sources
- https://support.microsoft.com/en-au/office/use-word-views-to-read-or-edit-your-document-bb918d39-fa40-461c-b503-873eddbdda43
- https://support.microsoft.com/en-us/office/read-documents-in-word-5ea57c11-94f1-4fa2-895a-bc5e6d204a81
- https://support.microsoft.com/en-us/office/word-options-display-8020151d-297e-473e-aa2f-83e12563c93c
- https://support.microsoft.com/en-us/accessibility/word/use-a-screen-reader-to-explore-and-navigate-word
- https://support.microsoft.com/en-us/word/customize-the-ribbon-in-word
- https://support.microsoft.com/en-gb/office/customize-the-quick-access-toolbar
- https://support.microsoft.com/en-au/office/show-or-hide-the-ribbon-in-office-d946b26e-0c8c-402d-a0f7-c6efa296b527
- https://support.microsoft.com/en-us/word/using-the-ruler-in-word
- https://support.microsoft.com/en-us/accessibility/word/keyboard-shortcuts-in-word
- https://support.microsoft.com/en-us/office/use-the-navigation-pane-in-word-394787be-bca7-459b-894e-3f8511515e55
- https://support.microsoft.com/en-us/word/training/show-word-count
- https://support.microsoft.com/en-us/office/track-changes-in-word-197ba630-0f5f-4a8e-9a77-3712475e806a
- https://support.microsoft.com/en-us/office/zoom-in-or-out-of-a-document-presentation-or-worksheet-0a0ebbed-10e7-444b-b16b-6f0c090f8ec7
- https://support.microsoft.com/en-us/office/customize-or-create-new-styles-d38d6e47-f6fc-48eb-a607-1eb120dec563
- https://support.microsoft.com/en-us/word/add-and-remove-styles-from-the-quick-styles-gallery
