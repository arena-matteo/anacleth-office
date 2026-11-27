---
id: DCK-SLD
title: Deck slides, layouts, sections and notes
app: deck
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/30_deck/302_masters-themes.md, kb/30_deck/303_text-shapes-images.md, kb/30_deck/300_ui-layout.md, kb/30_deck/307_shortcuts.md, kb/30_deck/308_file-io.md]
sources_count: 41
---

# Deck slides, layouts, sections and notes

A Deck presentation is an ordered list of slides. Each slide is based on a **layout**, and each layout belongs to a **slide master** (`302_masters-themes.md`). A layout supplies placeholders and design, and the slide holds its own content plus any overrides. Every slide can have speaker notes. All slides in a presentation share one slide size.

**Planner note:** the inheritance chain is master → layout → slide, for placeholder position, text styles, background and theme color mapping. Rendering, editing and "reset" all depend on it. Slide thumbnails (thumbnail pane, slide sorter, presenter view) need a fast, cached renderer for whole slides.

### DCK-SLD-001 — Presentation and slide model
- **User task:** Build a presentation as a sequence of slides.
- **Behavior:**
  - A new presentation starts with one title slide using the default layout.
  - Slides are listed in order. Each slide has an ID, a layout, its shape tree, its background (inherited unless overridden), a "hidden" flag, an optional section membership and notes.
  - Slide numbers shown on slides start at 1 by default. "Number slides from" changes the first number (DCK-SLD-010).
- **UI location:** Thumbnail pane; Slide Sorter (DCK-UI).
- **Inputs/outputs:** Presentation part, slide parts.
- **Edge cases:** A presentation with no slides is valid and shows an empty state with "Click to add first slide" [UNVERIFIED].
- **OOXML mapping:** `ppt/presentation.xml` [UNVERIFIED part name] `p:presentation` (`@firstSlideNum`) › `p:sldIdLst/p:sldId` (`@id`, `@r:id`) → slide parts `p:sld` (`@show`) › `p:cSld` (`@name`) › `p:spTree`.
- **Tier:** MVP
- **Depends on:** DCK-MST-001

### DCK-SLD-002 — Add, duplicate and delete slides
- **User task:** Add slides as the talk grows.
- **Behavior:**
  - New Slide (Ctrl+M) adds a slide after the current one, using the same layout (a title slide is followed by Title and Content [UNVERIFIED rule]). The New Slide drop-down shows the layout gallery.
  - Ctrl+Shift+D duplicates the selected slides.
  - Delete or Backspace in the thumbnail pane deletes the selected slides. Enter in the thumbnail pane inserts a new slide [UNVERIFIED].
  - In the last placeholder of a slide, Ctrl+Enter inserts a new slide.
- **UI location:** Home › Slides › New Slide; thumbnail pane context menu.
- **Inputs/outputs:** Slide list.
- **Edge cases:** Deleting all slides leaves an empty presentation. Undo restores deleted slides with their notes and comments.
- **OOXML mapping:** `p:sldIdLst` changes; slide parts and their relationships added or removed.
- **Tier:** MVP
- **Depends on:** DCK-SLD-001, DCK-SLD-004

### DCK-SLD-003 — Reorder, copy and paste slides
- **User task:** Change the order of slides or move them between presentations.
- **Behavior:**
  - Drag thumbnails in the thumbnail pane or the Slide Sorter.
  - Keyboard: Ctrl+Up and Ctrl+Down move the selected slides (or section) one position; Ctrl+Shift+Up and Ctrl+Shift+Down move them to the beginning or end.
  - Cut, Copy and Paste work on slides. When slides are pasted from another presentation, Paste Options offer Use Destination Theme (the default) or Keep Source Formatting (which brings the source master along).
- **UI location:** Thumbnail pane; Slide Sorter; context menu.
- **Inputs/outputs:** Slide list; possibly new masters and layouts.
- **Edge cases:** Keeping source formatting adds the source master and layouts. Identical masters should be de-duplicated [product decision].
- **OOXML mapping:** `p:sldIdLst` order; copied slide, layout and master parts.
- **Tier:** MVP
- **Depends on:** DCK-SLD-001, XCT-CLP-001

### DCK-SLD-004 — Slide layouts and placeholders
- **User task:** Start slides from consistent arrangements.
- **Behavior:**
  - Each master offers layouts. The product's own built-in set covers at least: Title Slide, Title and Content, Section Header, Two Content, Comparison, Title Only, Blank, Content with Caption, and Picture with Caption. The reference names Title, Title and Content, Comparison and Picture with Caption; the other names are [UNVERIFIED].
  - Placeholders are typed: title, centered title, subtitle, body, content (object), picture, chart, table, media, date, footer and slide number.
  - An empty placeholder shows prompt text and, for content placeholders, icons to insert a table, chart, picture or video.
- **UI location:** Home › Slides › Layout; slide canvas.
- **Inputs/outputs:** Layout reference; placeholders.
- **Edge cases:** A placeholder deleted from a slide can come back with Reset (DCK-SLD-005). Empty placeholders are not shown in Slide Show.
- **OOXML mapping:** Slide layout parts `p:sldLayout` (`@type` such as title | obj | secHead | twoObj | twoTxTwoObj | titleOnly | blank | objTx | picTx | cust …, `@matchingName`, `@userDrawn`); placeholders `p:nvPr/p:ph` (`@type` title | ctrTitle | subTitle | body | obj | pic | chart | tbl | media | dt | ftr | sldNum …, `@idx`, `@sz`, `@orient`, `@hasCustomPrompt`).
- **Tier:** MVP
- **Depends on:** DCK-MST-001

### DCK-SLD-005 — Apply and reset a layout
- **User task:** Change a slide's arrangement, or undo manual changes to it.
- **Behavior:** Home › Layout applies another layout to the selected slides. Content moves into matching placeholders, and content without a match is kept as free objects. Reset restores the placeholders' position, size and formatting from the layout and brings back missing placeholders.
- **UI location:** Home › Slides › Layout, Reset.
- **Inputs/outputs:** Slide-to-layout relationship.
- **Edge cases:** Matching uses placeholder type and index [UNVERIFIED exact algorithm]. The rules must be documented so that results are predictable.
- **OOXML mapping:** The slide's relationship to `p:sldLayout`; `p:ph/@idx`.
- **Tier:** MVP
- **Depends on:** DCK-SLD-004

### DCK-SLD-006 — AutoFit and overflowing text
- **User task:** Handle text that does not fit its placeholder.
- **Behavior:** By default, AutoFit shrinks text (font size and line spacing) to fit the placeholder. When a placeholder overflows, an AutoFit Options button appears with:
  - AutoFit Text, the default.
  - Stop Fitting Text.
  - Split Text Between Two Slides: a new slide with the same title, and the text divided roughly evenly.
  - Continue on a New Slide: a new slide with the same title.
  - Change to Two Columns.
  - Control AutoCorrect options.

  The button appears only for placeholders, not text boxes.
- **UI location:** AutoFit Options button at the lower left of the placeholder.
- **Inputs/outputs:** Text body fit properties; new slides.
- **Edge cases:** Stored shrink values (font scale, line-spacing reduction) in received files must be honored, so that text does not reflow differently.
- **OOXML mapping:** `a:bodyPr` › `a:normAutofit` (`@fontScale`, `@lnSpcReduction`) | `a:spAutoFit` | `a:noAutofit`; `@numCol` for columns.
- **Tier:** V1
- **Depends on:** DCK-OBJ-001

### DCK-SLD-007 — Sections
- **User task:** Group slides into named parts.
- **Behavior:** Add Section, available by right-clicking between slides or from Home › Section, inserts a section and asks for its name. Sections can be renamed, removed (keeping the slides), removed together with their slides, moved up or down, and collapsed or expanded; a collapsed section shows its slide count. Sections appear in the thumbnail pane and the Slide Sorter.
- **UI location:** Home › Slides › Section; thumbnail pane context menu.
- **Inputs/outputs:** Section list.
- **Edge cases:** Moving a section moves its slides. Ctrl+Up and Ctrl+Down also move sections.
- **OOXML mapping:** `p:presentation/p:extLst` › `p14:sectionLst/p14:section` (`@name`, `@id`) › `p14:sldIdLst/p14:sldId`.
- **Tier:** V1
- **Depends on:** DCK-SLD-003

### DCK-SLD-008 — Hide a slide
- **User task:** Keep a slide in the file but skip it during the show.
- **Behavior:** Hide Slide toggles the flag. Hidden slides show a slash through their number in thumbnails, stay in the file, and are skipped in Slide Show. The presenter can still show them from Presenter view or the slide grid (DCK-SHW).
- **UI location:** Thumbnail context menu › Hide Slide / Unhide Slide; Slide Show › Hide Slide.
- **Inputs/outputs:** Slide flag.
- **Edge cases:** Hidden slides are included in printing and PDF export unless excluded [UNVERIFIED default].
- **OOXML mapping:** `p:sld/@show="0"`.
- **Tier:** V1
- **Depends on:** DCK-SLD-001

### DCK-SLD-009 — Slide size
- **User task:** Fit slides to the screen or paper.
- **Behavior:**
  - Design › Slide Size offers Standard (4:3), Widescreen (16:9, the default for new presentations) and Custom Slide Size.
  - The Custom Slide Size dialog sets: "Slides sized for" (presets such as on-screen ratios, Letter, A3, A4, B4, B5, Overhead, Banner, 35mm and custom), width and height (in inches, centimeters or pixels), "Number slides from", and the orientation of slides and of notes and handouts.
  - When scaling to a different size, the choice is Maximize (content grows and may overflow) or Ensure Fit (content shrinks to fit).
- **UI location:** Design › Customize › Slide Size.
- **Inputs/outputs:** Presentation slide size.
- **Edge cases:** The size applies to all slides. Rescaling changes object geometry and font sizes, so it must be one undo step.
- **OOXML mapping:** `p:sldSz` (`@cx`, `@cy` in EMU, `@type` screen4x3 | screen16x9 | screen16x10 | letter | A3 | A4 | B4ISO | B5ISO | overhead | banner | 35mm | custom …); `p:notesSz`; `p:presentation/@firstSlideNum`.
- **Tier:** MVP
- **Depends on:** DCK-SLD-001

### DCK-SLD-010 — Slide numbers, date and footer
- **User task:** Show slide numbers, the date or a footer on slides.
- **Behavior:**
  - Insert › Header & Footer (or Slide Number, or Date & Time) opens a dialog with a Slide tab and a Notes and Handouts tab.
  - The Slide tab sets:
    - Date and time: update automatically (with a format) or fixed.
    - Slide number.
    - Footer text.
    - "Don't show on title slide".
  - Apply affects the selected slides; Apply to All affects every slide.
  - The values appear in the layout's date, footer and slide-number placeholders.
- **UI location:** Insert › Text › Header & Footer.
- **Inputs/outputs:** Placeholder visibility and text.
- **Edge cases:** If a layout or master lacks those placeholders, nothing appears. "Number slides from" (DCK-SLD-009) changes the numbering.
- **OOXML mapping:** `p:hf` (`@sldNum`, `@hdr`, `@ftr`, `@dt`) on masters; `p:ph[@type="sldNum"|"dt"|"ftr"]` on slides with `a:fld` (`@type` slidenum, datetime…).
- **Tier:** MVP
- **Depends on:** DCK-SLD-004

### DCK-SLD-011 — Slide background
- **User task:** Color or picture the background of slides.
- **Behavior:**
  - Design › Format Background opens a pane with fills: solid, gradient, picture or texture (with transparency, tiling and offsets), and pattern.
  - "Hide background graphics" hides the master's graphics on this slide [UNVERIFIED label].
  - Changes apply to the current slide. Apply to All applies them to all slides, and Reset Background returns to the layout's background.
- **UI location:** Design › Customize › Format Background; slide context menu.
- **Inputs/outputs:** Slide background override.
- **Edge cases:** Background pictures can be large; compression applies (DCK-OBJ).
- **OOXML mapping:** `p:cSld/p:bg` › `p:bgPr` (fill + `a:effectLst`) or `p:bgRef` (theme style); `p:sld/@showMasterSp` for hiding master graphics.
- **Tier:** V1
- **Depends on:** DCK-MST-001

### DCK-SLD-012 — Speaker notes
- **User task:** Write what to say for each slide.
- **Behavior:** The Notes pane below the slide in Normal view is opened with the Notes button on the status bar or View › Notes, and its border can be dragged to resize it. Notes support basic text formatting. Notes Page view shows the slide image and notes as a printable page (DCK-SHW for presenter use; printing of notes is in XCT-PRN-001).
- **UI location:** Notes pane; View › Notes Page.
- **Inputs/outputs:** Notes slide per slide.
- **Edge cases:** Notes are not shown to the audience. Notes pages have their own master (notes master, DCK-MST).
- **OOXML mapping:** Notes slide part `p:notes` related to the slide, with a body placeholder holding the text; notes master `p:notesMaster`.
- **Tier:** MVP
- **Depends on:** DCK-SLD-001

### DCK-SLD-013 — Reuse slides from another presentation
- **User task:** Bring in slides from another local file.
- **Behavior:** Home › New Slide › Reuse Slides opens a pane in which a local presentation can be browsed. Click a slide to insert it, or insert all. "Keep source formatting" keeps the source design; otherwise the slides take the destination's design. Inserted slides are independent copies.
- **UI location:** Home › Slides › New Slide › Reuse Slides.
- **Inputs/outputs:** Copied slides.
- **Edge cases:** Reusing slides from cloud locations is not offered (offline).
- **OOXML mapping:** As DCK-SLD-003.
- **Tier:** V1
- **Depends on:** DCK-SLD-003, DCK-IO-001

### DCK-SLD-014 — Slide titles for accessibility
- **User task:** Give every slide a title for navigation and screen readers.
- **Behavior:** Slides should have titles. The accessibility checker flags slides without them (XCT-ACC-006). "Add Hidden Slide Title" inserts a title placeholder positioned off-slide: it is invisible in the show but available to assistive technology. Titles are also used in Outline view and in hyperlink and zoom pickers.
- **UI location:** Review › Check Accessibility; Accessibility ribbon.
- **Inputs/outputs:** Title placeholders.
- **Edge cases:** none
- **OOXML mapping:** `p:ph[@type="title"]` positioned outside the slide area.
- **Tier:** V1
- **Depends on:** DCK-SLD-004, XCT-ACC-006

### DCK-SLD-015 — Zoom links (summary, section and slide zoom)
- **User task:** Navigate a talk non-linearly from an overview slide.
- **Behavior:** Insert › Zoom creates a summary zoom (thumbnails of chosen sections on a new slide), a section zoom, or a slide zoom. Clicking a zoom thumbnail in the show jumps to that part and returns afterwards.
- **UI location:** Insert › Links › Zoom.
- **Inputs/outputs:** Zoom objects.
- **Edge cases:** Received zooms show their stored thumbnails when not supported.
- **OOXML mapping:** Zoom objects stored as extensions with fallback pictures [UNVERIFIED element names].
- **Tier:** V2
- **Depends on:** DCK-SLD-007, DCK-SHW-001

### DCK-SLD-016 — Designer and AI-generated slides
- **User task:** Get automatic design suggestions or generated content.
- **Behavior:** Not supported. Designer suggestions and Copilot generation depend on online services.
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** OUT (requires online services; violates the offline constraint)
- **Depends on:** DCK-SLD-004

## Sources
- https://support.microsoft.com/en-us/powerpoint/basic-tasks-for-creating-a-powerpoint-presentation
- https://support.microsoft.com/en-US/accessibility/powerpoint/use-a-screen-reader-to-work-with-slides-in-powerpoint
- https://support.microsoft.com/en-us/office/use-keyboard-shortcuts-to-create-powerpoint-presentations-ebb3d20e-dcd4-444f-a38e-bb5c5ed180f4
- https://support.microsoft.com/en-us/office/copy-and-paste-your-slides-1fe39ace-4df6-4346-b724-30a6e2c0aeab
- https://support.microsoft.com/en-us/office/what-is-a-slide-layout-99da5716-92ee-4b6a-a0b5-beea45150f3a
- https://support.microsoft.com/en-us/office/apply-a-slide-layout-158e6dba-e53e-479b-a6fc-caab72609689
- https://support.microsoft.com/en-us/powerpoint/split-body-text-between-two-slides
- https://support.microsoft.com/en-us/powerpoint/training/organize-your-powerpoint-slides-into-sections
- https://support.microsoft.com/en-us/office/hide-or-show-a-slide-8313e1ec-3e20-4464-952f-387931554d69
- https://support.microsoft.com/en-US/PowerPoint/change-the-size-of-your-powerpoint-slides
- https://support.microsoft.com/en-us/office/change-the-starting-slide-number-04452ff5-03e3-4ed9-acd0-f9ace19a05db
- https://support.microsoft.com/en-us/powerpoint/insert-or-change-the-slide-numbers-date-or-footer-for-on-screen-slides-in-powerpoint
- https://support.microsoft.com/en-us/powerpoint/change-the-background-of-slides
- https://support.microsoft.com/en-us/office/add-a-background-picture-to-your-slides-a6875594-f531-4e8b-97ff-cbd05634ab18
- https://support.microsoft.com/en-us/accessibility/powerpoint/use-a-screen-reader-to-read-or-add-speaker-notes-and-comments-in-powerpoint
- https://support.microsoft.com/en-us/powerpoint/edit-page-numbering-footers-and-headers-for-notes-pages-in-powerpoint
- https://support.microsoft.com/en-us/office/reuse-import-slides-from-another-presentation-c67671cd-386b-45dd-a1b4-1e656458bb86
- https://support.microsoft.com/en-us/powerpoint/title-a-slide
- https://support.microsoft.com/en-us/powerpoint/show-or-hide-slide-thumbnails
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.presentation
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.slideidlist
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.slideid
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.slidesize
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.slidesizevalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.notessize
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.slide
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.commonslidedata
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.background
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.backgroundproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.placeholdershape
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.placeholdervalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.slidelayout
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.slidelayoutvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.notesslide
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.headerfooter
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2010.powerpoint.section
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2010.powerpoint.sectionlist
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.normalautofit
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.field
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.notesmaster
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.backgroundstylereference
