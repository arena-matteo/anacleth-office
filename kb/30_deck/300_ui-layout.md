---
id: DCK-UI
title: Deck screen layout
app: deck
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/30_deck/301_slides-and-layouts.md, kb/30_deck/306_slideshow-presenter-view.md, kb/30_deck/307_shortcuts.md, kb/30_deck/302_masters-themes.md, kb/40_cross-cutting.md]
sources_count: 18
---

# Deck screen layout

This file describes the regions of the Deck window, its views and panes, and the slide sorter and presenter view screens. Wireframes are schematic and drawn from scratch; they show placement only, not the reference's artwork. [MVP] marks parts required in the first release; other marks follow the tier of the linked feature.

### DCK-UI-001 — Main window (Normal view)
- **User task:** Build slides with an overview of the deck.
- **Behavior:** The window has these regions, from top to bottom:
  - Title bar with the Quick Access Toolbar.
  - Ribbon (DCK-UI-002).
  - Workspace, split into three parts:
    - Thumbnail pane on the left. It can be resized or collapsed into a Thumbnails bar. Ctrl+Shift+Tab switches it to Outline view (DCK-UI-004).
    - Slide pane in the center, which edits the current slide.
    - Notes pane below the slide (DCK-SLD-012). It can be resized and toggled.
  - Task panes on the right: Format, Animation, Selection, Comments, Design.
  - Status bar (DCK-UI-006).

  F6 and Shift+F6 cycle focus clockwise and counter-clockwise through the panes.
- **UI location:** Whole window.
- **Inputs/outputs:** View state (pane sizes, zoom) stored in view properties.
- **Edge cases:** Narrow windows collapse the thumbnail pane first.
- **OOXML mapping:** View properties part `p:viewPr` (`@lastView`, `@showComments`) › `p:normalViewPr` (`@horzBarState`, `@vertBarState`, restored pane sizes [UNVERIFIED children]).
- **Tier:** MVP
- **Depends on:** SHL-WIN-001, XCT-ACC-001

#### Wireframe: Deck main window (Normal view)

```text
+----------------------------------------------------------------------------------+
| [QAT: Save Undo Redo Start]        Pitch.pptx - Deck                    [_][#][X] | [MVP]
+----------------------------------------------------------------------------------+
| File | Home | Insert | Design | Transitions | Animations | Slide Show | Review | View| [MVP]
| [ ribbon groups for the selected tab ...................................... ] [^]  |
+---------+-----------------------------------------------------------+------------+
| 1 [===] |                                                           | Format     | [MVP]
|         |   +---------------------------------------------------+   | Shape pane |
| 2 [===] |   |  Click to add title                               |   | (context)  | panes [MVP]
|   ----- |   |                                                   |   |            |
| 3 [===] |   |  • Click to add text                              |   |            |
| (hidden |   |                                                   |   |            |
|  4 \==) |   +---------------------------------------------------+   |            | hidden mark [V1]
|  thumb- |-----------------------------------------------------------|            |
|  nails  | Click to add notes                       (Notes pane)     |            | [MVP]
+---------+-----------------------------------------------------------+------------+
| Slide 2 of 12 | English (US) | [Notes] [Comments] | [N][S][R][>] -[====]+ [fit]  | [MVP]
+----------------------------------------------------------------------------------+
  [N] Normal  [S] Slide Sorter  [R] Reading View (V2)  [>] Slide Show
```

### DCK-UI-002 — Ribbon
- **User task:** Find commands grouped by task.
- **Behavior:**
  - Tabs: File, Home, Insert, Design, Transitions, Animations, Slide Show, Review, View.
  - Contextual tabs: Shape Format, Picture Format, Table Design, Table Layout, Chart Design, Format, Video Format, Playback, Audio Format, and Slide Master/Notes Master/Handout Master in master views.
  - KeyTips: Alt with F (File), H (Home), N (Insert), G (Design), K (Transitions), A (Animations), S (Slide Show), R (Review), W (View). Ctrl+F1 expands or collapses the ribbon.
  - Tabs not offered: Draw (ink OUT), Record (screen and camera recording OUT; narration is under Slide Show, DCK-SHW-010), Help (help is local).
- **UI location:** Top of window.
- **Inputs/outputs:** Commands.
- **Edge cases:** Groups collapse at narrow widths. KeyTips ship with XCT-ACC-007 (V1).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** DCK-UI-001

#### Wireframe: Deck ribbon (Home tab)

```text
+--------------------------------------------------------------------------------------------+
| File | [Home] | Insert | Design | Transitions | Animations | Slide Show | Review | View       | [MVP]
+----------+-------------------+------------------------+------------------------+-----------+
| Paste    | New    Layout v   | [Font     v][24 v] A^ Av| [*=][1=] <- ->  [||] v | Shapes  v | 
| Cut Copy | Slide v Reset     | B I U S ab AV Aa [A]   | [=L][=C][=R][=J] [1.0v]| Arrange v |
| FmtPaint |        Section v  |                        | TextDir v AlignText v  | QuickStyl |
+- Clipboard -- Slides ---------- Font [>] --------------- Paragraph [>] ---------- Drawing ---+
| Find  Replace v  Select v                                                                   |
+------------------------------------ Editing -----------------------------------------------+
  [MVP]: Clipboard, Slides (New Slide, Layout, Reset), Font, Paragraph, Editing,
         Drawing › Shapes, Arrange
  [V1]:  Section, Columns [||], Text Direction, Quick Styles
  [>] = dialog launcher: Font dialog, Paragraph dialog (DCK-OBJ-002)
```

### DCK-UI-003 — Slide Sorter view
- **User task:** See all slides at once and reorganize them.
- **Behavior:**
  - Slides appear as a grid of thumbnails in order, grouped by section when sections exist (collapsible). Each thumbnail shows its number, a hidden-slide mark, transition and animation indicators, and rehearsed timings.
  - Slides can be dragged to reorder, and multi-selected with Ctrl+A, Ctrl+click and Shift+click.
  - Commands available on the selection: Cut, Copy, Paste, Duplicate, Delete, Hide, Section, and apply transitions.
  - Zoom changes the thumbnail size.
- **UI location:** View › Presentation Views › Slide Sorter; status bar button.
- **Inputs/outputs:** Slide order and selection.
- **Edge cases:** Slide content cannot be edited here. Double-clicking a slide opens it in Normal view [UNVERIFIED].
- **OOXML mapping:** `p:viewPr/p:sorterViewPr`; `p:viewPr/@lastView`.
- **Tier:** MVP
- **Depends on:** DCK-SLD-003, DCK-UI-001

#### Wireframe: Slide Sorter

```text
+----------------------------------------------------------------------------------+
| ...ribbon...                                                                      |
+----------------------------------------------------------------------------------+
| v Introduction (3 slides)                                                         | sections [V1]
|  +-----------+   +-----------+   +-----------+                                    |
|  |  [title]  |   |  ======   |   |  ==  ==   |                                    | [MVP]
|  |           |   |  ======   |   |  ==  ==   |                                    |
|  +-----------+   +-----------+   +-----------+                                    |
|   1   *  0:15     2   *          3  (\) hidden                                     | * = has transition/animation [V1]
|                                                                                   | 0:15 = rehearsed timing [V2]
| > Results (5 slides)  -- collapsed --                                             | [V1]
| v Next steps (2 slides)                                                           |
|  +-----------+   +-----------+                                                    |
|  |  ======   |   |  [blank]  |  <- drag to reorder (insertion bar shows)          | [MVP]
|  +-----------+   +-----------+                                                    |
|   9               10                                                              |
+----------------------------------------------------------------------------------+
| Slide Sorter | 12 slides |                           [N][S][R][>] -[====]+       | [MVP]
+----------------------------------------------------------------------------------+
```

### DCK-UI-004 — Outline view
- **User task:** Write and reorganize the text of the deck like an outline.
- **Behavior:** Outline view shows only the text of slide titles and body placeholders, not pictures or other objects. Each slide is a top-level item. Tab and Shift+Tab demote and promote; demoting a title merges it into the previous slide, and promoting a level-1 bullet creates a new slide [UNVERIFIED promote/demote effects]. Alt+Shift+1 shows titles only; Alt+Shift+Plus and Alt+Shift+Minus expand and collapse.
- **UI location:** View › Presentation Views › Outline View; Ctrl+Shift+Tab.
- **Inputs/outputs:** Slide text edits.
- **Edge cases:** Text in non-placeholder text boxes is not shown.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** DCK-OBJ-001, DCK-SLD-002

### DCK-UI-005 — Notes Page, Reading View and master views
- **User task:** Switch to the view that suits the task.
- **Behavior:** Notes Page shows the printable notes page (DCK-MST-010). Reading View plays the show in a window with a status bar for navigation (V2). Slide, Notes and Handout master views are covered in DCK-MST-002, DCK-MST-010 and DCK-MST-011.
- **UI location:** View › Presentation Views; View › Master Views.
- **Inputs/outputs:** View mode.
- **Edge cases:** none
- **OOXML mapping:** `p:viewPr/@lastView`.
- **Tier:** V1
- **Depends on:** DCK-MST-010, DCK-SHW-001

### DCK-UI-006 — Status bar
- **User task:** See position and switch views quickly.
- **Behavior:** Shows "Slide n of N", the language, Notes and Comments toggles, buttons for Normal, Slide Sorter, Reading View and Slide Show, and the zoom slider with a fit-to-window button [UNVERIFIED label].
- **UI location:** Bottom of window.
- **Inputs/outputs:** Display; view switching.
- **Edge cases:** The accessibility status indicator is included when the checker runs in the background (XCT-ACC-006) [UNVERIFIED].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** DCK-UI-001

### DCK-UI-007 — Zoom
- **User task:** Enlarge or shrink the slide on screen.
- **Behavior:** The zoom slider, Ctrl+mouse wheel, View › Zoom (Alt, W, Q opens the Zoom dialog), and Fit to Window. Zoom is kept per pane: slide pane, thumbnails, and sorter.
- **UI location:** Status bar; View › Zoom.
- **Inputs/outputs:** Zoom level.
- **Edge cases:** Zoom does not affect the show.
- **OOXML mapping:** `p:viewPr` scale settings [UNVERIFIED].
- **Tier:** MVP
- **Depends on:** XCT-ACC-004

### DCK-UI-008 — Presenter View screen
- **User task:** Deliver the talk with notes and a preview of what comes next.
- **Behavior:** Screen layout for the behavior in DCK-SHW-003:
  - Top bar: timer with pause and reset, clock, Display Settings, and End Slide Show.
  - Left: the current slide, large.
  - Right: the next slide or animation step above the notes, which have text-size controls.
  - Bottom: the tool row (pen and laser, See all slides, zoom, black screen, and more) and navigation with "Slide n of N".
- **UI location:** The second display, or a window when a single display is used.
- **Inputs/outputs:** See DCK-SHW-003.
- **Edge cases:** Notes text size changes only the view, not the notes.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** DCK-SHW-003

#### Wireframe: Presenter View

```text
+------------------------------------------------------------------------------------+
| [|| 0:12:45 (reset)]      10:42 AM       [Display Settings v]   [End Slide Show]   | [MVP]
+---------------------------------------------------+--------------------------------+
|                                                   |  Next:                         |
|   +-------------------------------------------+   |  +--------------------------+  | [MVP]
|   |                                           |   |  |   (next slide / step)    |  |
|   |            CURRENT SLIDE                  |   |  +--------------------------+  |
|   |       (what the audience sees)            |   |--------------------------------|
|   |                                           |   |  Notes:                        | [MVP]
|   |                                           |   |  - Mention Q3 growth           |
|   +-------------------------------------------+   |  - Ask for questions           |
|                                                   |                     [A+] [A-]  | [MVP]
+---------------------------------------------------+--------------------------------+
| [pen/laser v] [see all] [zoom] [black] [...]    <  Slide 4 of 12  >                | tools [V1], see all [MVP],
+------------------------------------------------------------------------------------+ zoom [V2], black [MVP]
```

### DCK-UI-009 — Panes: Format, Animation, Selection, Comments
- **User task:** Edit object properties and lists in docked panes.
- **Behavior:**
  - Panes dock on the right and can be closed (Ctrl+Space, then C) or moved.
  - The Format pane is contextual and shows the shape, picture, text, axis or background, depending on the selection.
  - The Animation pane is described in DCK-ANI-003, the Selection pane in DCK-OBJ-009, and comments in DCK-UI-010.
- **UI location:** Right side of the window.
- **Inputs/outputs:** Pane state.
- **Edge cases:** Panes keep their own focus loop for keyboard users (F6).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** DCK-UI-001

### DCK-UI-010 — Comments in Deck
- **User task:** Discuss slides with reviewers through files.
- **Behavior:** Comments are anchored to a slide, an object or a text range, threaded, and can be resolved. They are shown in the Comments pane and by markers on the slide. Ctrl+Alt+M inserts a comment. Behavior otherwise matches PAG-REV-001 (no @mention notifications). Comments are not shown in the slide show.
- **UI location:** Review › Comments; status bar Comments button.
- **Inputs/outputs:** Comment threads.
- **Edge cases:** Legacy and modern comment storage formats both exist in received files and must be read [UNVERIFIED part names].
- **OOXML mapping:** Comment parts: legacy `p:cmLst`; modern threaded comments in extension parts [UNVERIFIED namespace and part names].
- **Tier:** V1
- **Depends on:** PAG-REV-001, DCK-UI-009

## Sources
- https://support.microsoft.com/en-us/office/choose-the-right-view-for-the-task-in-powerpoint-21332d8d-adbc-4717-a2c6-e25a697b40e9
- https://support.microsoft.com/en-us/powerpoint/show-or-hide-slide-thumbnails
- https://support.microsoft.com/en-us/office/use-keyboard-shortcuts-to-create-powerpoint-presentations-ebb3d20e-dcd4-444f-a38e-bb5c5ed180f4
- https://support.microsoft.com/en-us/office/use-keyboard-shortcuts-to-deliver-powerpoint-presentations-1524ffce-bd2a-45f4-9a7f-f18b992b93a0
- https://support.microsoft.com/en-us/office/start-the-presentation-and-see-your-notes-in-presenter-view-4de90e28-487e-435c-9401-eb49a3801257
- https://support.microsoft.com/en-us/powerpoint/training/use-presenter-view-in-powerpoint
- https://support.microsoft.com/en-us/powerpoint/training/organize-your-powerpoint-slides-into-sections
- https://support.microsoft.com/en-us/office/hide-or-show-a-slide-8313e1ec-3e20-4464-952f-387931554d69
- https://support.microsoft.com/en-us/powerpoint/basic-tasks-for-creating-a-powerpoint-presentation
- https://support.microsoft.com/en-us/powerpoint/use-the-selection-pane-to-manage-objects-in-documents
- https://support.microsoft.com/en-us/accessibility/powerpoint/use-a-screen-reader-to-read-or-add-speaker-notes-and-comments-in-powerpoint
- https://support.microsoft.com/en-us/office/zoom-in-or-out-of-a-document-presentation-or-worksheet-0a0ebbed-10e7-444b-b16b-6f0c090f8ec7
- https://support.microsoft.com/en-au/office/show-or-hide-the-ribbon-in-office-d946b26e-0c8c-402d-a0f7-c6efa296b527
- https://support.microsoft.com/en-us/office/create-a-self-running-presentation-57fc41ae-f36a-4fb5-94a3-52d5bc466037
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.viewproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.normalviewproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.sorterviewproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.commentlist
