---
id: DCK-MST
title: Deck slide masters, themes, templates, notes and handout masters
app: deck
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/30_deck/301_slides-and-layouts.md, kb/30_deck/303_text-shapes-images.md, kb/30_deck/300_ui-layout.md, kb/20_page/202_styles.md, kb/10_grid/12_formatting.md]
sources_count: 32
---

# Deck slide masters, themes, templates, notes and handout masters

A **slide master** defines the design that its layouts and slides inherit: theme (colors, fonts, effects), background, the text styles of title, body and other text (nine levels each), placeholders and decorative graphics. A presentation can contain several masters, each with its own theme and layouts. The notes master and the handout master control printed notes pages and handouts. The theme model is shared with Grid (GRD-FMT-017/018) and Page (PAG-STY-012).

**Planner note:**
- Built-in themes, variants, layouts and template content shipped with Deck must be designed for the product. The reference's themes and artwork are not reproduced (IP hygiene).
- Received themes are rendered as stored.

### DCK-MST-001 — Slide master model
- **User task:** Control the design of all slides from one place.
- **Behavior:**
  - A master holds: a theme reference, a color map (mapping theme colors to text and background roles), a background, placeholders (title, body, date, footer, slide number), other shapes, and text styles for title, body and other text.
  - Each layout under the master inherits from it and can override any of these.
  - Slides inherit from their layout. A change to the master propagates to every layout and slide that has not overridden it.
- **UI location:** View › Master Views › Slide Master (DCK-MST-002).
- **Inputs/outputs:** Master and layout parts.
- **Edge cases:** Layouts and slides can hide master graphics. Unused masters are deleted on save unless preserved (DCK-MST-003).
- **OOXML mapping:** `p:presentation/p:sldMasterIdLst` → `p:sldMaster` › `p:cSld` (background and shape tree), `p:clrMap` (`@bg1`, `@tx1`, `@bg2`, `@tx2`, `@accent1`…, `@hlink`, `@folHlink`), `p:sldLayoutIdLst`, `p:txStyles` (`p:titleStyle`, `p:bodyStyle`, `p:otherStyle` with `a:lvl1pPr`…`a:lvl9pPr`), `p:hf`; theme part `a:theme`.
- **Tier:** MVP
- **Depends on:** GRD-FMT-017

### DCK-MST-002 — Slide Master view
- **User task:** Edit masters and layouts.
- **Behavior:**
  - View › Slide Master shows the masters (large thumbnails) with their layouts (smaller thumbnails below) in the thumbnail pane.
  - The Slide Master tab offers: Insert Slide Master, Insert Layout, Delete, Rename, Preserve [UNVERIFIED label]; Master Layout (which master placeholders exist) [UNVERIFIED label]; Insert Placeholder (content, text, picture, chart, table, media and others); a Title and Footers toggle per layout; Themes, Colors, Fonts, Effects and Background Styles; Hide Background Graphics [UNVERIFIED label]; Slide Size; and Close Master View.
  - Prompt text in placeholders, such as "Click to edit Master title style", can be replaced with custom prompts.
- **UI location:** View › Master Views › Slide Master; Slide Master tab.
- **Inputs/outputs:** Master and layout edits.
- **Edge cases:** Layouts in use by slides cannot be deleted [UNVERIFIED]. Renaming a layout changes only its name.
- **OOXML mapping:** As DCK-MST-001; `p:sldLayout/p:cSld/@name`; `p:ph/@hasCustomPrompt`.
- **Tier:** V1
- **Depends on:** DCK-MST-001, DCK-UI-001

### DCK-MST-003 — Multiple masters and preserving masters
- **User task:** Use more than one design in a presentation.
- **Behavior:** Insert Slide Master adds a new master below the existing ones. Applying a theme to a selected master (Design › Themes, with "Apply to Selected Slides" or "Apply to Matching Slides" [UNVERIFIED labels]) gives it a different design. Preserve keeps a master in the file even when no slide uses it. Masters can be copied between presentations, with Use Destination Theme or Keep Source Formatting.
- **UI location:** Slide Master tab; Design › Themes context menu.
- **Inputs/outputs:** Several masters.
- **Edge cases:** Applying a theme to the whole presentation replaces non-preserved masters, which discards customizations unless they were saved as a theme.
- **OOXML mapping:** `p:sldMaster/@preserve`, `p:sldLayout/@preserve`.
- **Tier:** V1
- **Depends on:** DCK-MST-002

### DCK-MST-004 — Themes and variants
- **User task:** Change the overall look in one click.
- **Behavior:**
  - Design › Themes shows a gallery of themes, with live preview, plus Browse for Themes to load a local `.thmx`.
  - Variants offer alternative color, font, effects and background-style combinations for the current theme.
  - Applying a theme changes the masters, layouts and every object that uses theme colors, fonts or styles.
  - The built-in theme set is the product's own (IP hygiene).
- **UI location:** Design › Themes; Design › Variants.
- **Inputs/outputs:** Theme part(s).
- **Edge cases:** Directly formatted objects keep their explicit colors.
- **OOXML mapping:** `a:theme` (`a:themeElements` › `a:clrScheme`, `a:fontScheme`, `a:fmtScheme`); `a:objectDefaults`, `a:extraClrSchemeLst` [UNVERIFIED].
- **Tier:** MVP
- **Depends on:** DCK-MST-001

### DCK-MST-005 — Theme colors
- **User task:** Use a brand palette.
- **Behavior:**
  - A theme color set has 12 slots: four text and background colors (Dark 1, Light 1, Dark 2, Light 2), six accents, a hyperlink color and a followed hyperlink color.
  - Customize Colors edits the slots and saves the result as a named custom set, which can be reused in other documents.
  - Color pickers show the theme colors with tints and shades.
- **UI location:** Design › Variants › Colors › Customize Colors.
- **Inputs/outputs:** Color scheme.
- **Edge cases:** Hyperlink color changes apply throughout the presentation. Custom sets are stored in the data folder (SHL-PRT-001).
- **OOXML mapping:** `a:clrScheme` (`a:dk1`, `a:lt1`, `a:dk2`, `a:lt2`, `a:accent1`…`a:accent6`, `a:hlink`, `a:folHlink`).
- **Tier:** V1
- **Depends on:** DCK-MST-004, SHL-PRT-001

### DCK-MST-006 — Theme fonts and default font
- **User task:** Set the heading and body fonts everywhere.
- **Behavior:** Theme fonts are a heading (major) font and a body (minor) font, with optional per-script fonts. Customize Fonts creates a named pair. Changing the theme fonts updates all text that uses "+Headings" or "+Body". "Change the default font" is achieved through theme fonts or master text styles [UNVERIFIED reference method].
- **UI location:** Design › Variants › Fonts; Slide Master › Fonts › Customize Fonts.
- **Inputs/outputs:** Font scheme.
- **Edge cases:** Missing theme fonts are substituted (XCT-FNT-002).
- **OOXML mapping:** `a:fontScheme` › `a:majorFont`, `a:minorFont` (`a:latin`, `a:ea`, `a:cs`, `a:font` per script); text using `+mj-lt` and `+mn-lt` font references [UNVERIFIED notation].
- **Tier:** V1
- **Depends on:** DCK-MST-004, XCT-FNT-001

### DCK-MST-007 — Theme effects and background styles
- **User task:** Give shapes and backgrounds a consistent style.
- **Behavior:** The effects set defines fill, line, effect and background style matrices that shape styles reference (subtle to intense). Background Styles offers the theme's background variants.
- **UI location:** Design › Variants › Effects, Background Styles.
- **Inputs/outputs:** Format scheme.
- **Edge cases:** Received 3-D or complex effects may be approximated (DCK-OBJ rendering).
- **OOXML mapping:** `a:fmtScheme` (`a:fillStyleLst`, `a:lnStyleLst`, `a:effectStyleLst`, `a:bgFillStyleLst`) [UNVERIFIED child names]; `p:bgRef/@idx`.
- **Tier:** V2
- **Depends on:** DCK-MST-004

### DCK-MST-008 — Save a theme
- **User task:** Reuse a design in other presentations.
- **Behavior:** Themes › Save Current Theme writes a `.thmx` file with colors, fonts, effects, background and master/layout design into the data folder's themes directory. It then appears under Custom in the Themes gallery, and Grid and Page can use its colors and fonts.
- **UI location:** Design › Themes › Save Current Theme.
- **Inputs/outputs:** `.thmx` file.
- **Edge cases:** none
- **OOXML mapping:** `.thmx` package with the theme part and a presentation-like structure [UNVERIFIED structure].
- **Tier:** V2
- **Depends on:** DCK-MST-004, SHL-PRT-001

### DCK-MST-009 — Templates (.potx)
- **User task:** Start presentations from a corporate or personal template.
- **Behavior:** Save As › PowerPoint Template writes `.potx`, including masters, layouts, theme and any sample slides, into the data folder's templates directory. File › New lists local templates (SHL-LCH-007). Opening a `.potx` creates an untitled presentation.
- **UI location:** File › Save As; File › New.
- **Inputs/outputs:** `.potx` package.
- **Edge cases:** Online template galleries are OUT (offline).
- **OOXML mapping:** Template main content type [UNVERIFIED exact string].
- **Tier:** V1
- **Depends on:** DCK-IO-002, SHL-LCH-007

### DCK-MST-010 — Notes master and Notes Page view
- **User task:** Design printed speaker notes pages.
- **Behavior:**
  - View › Notes Master edits the layout of notes pages: slide image, notes body, header, footer, date and page number placeholders, page orientation, background and logos.
  - The notes body text defaults to 12 points.
  - Notes Page view shows each slide's page; charts and pictures can be added to it.
  - A broken notes page can be repaired with Notes Layout › Reapply master, keeping the body.
- **UI location:** View › Master Views › Notes Master; View › Notes Page.
- **Inputs/outputs:** Notes master part; notes slides.
- **Edge cases:** Unchecking "Body" when reapplying the notes layout deletes that slide's notes. Warn before doing so.
- **OOXML mapping:** `p:notesMasterIdLst` → `p:notesMaster` (placeholders `sldImg`, `body`, `hdr`, `ftr`, `dt`, `sldNum`; `p:notesStyle` [UNVERIFIED]).
- **Tier:** V1
- **Depends on:** DCK-SLD-012

### DCK-MST-011 — Handout master
- **User task:** Design printed handouts.
- **Behavior:** View › Handout Master sets the slides per page (1, 2, 3, 4, 6, 9, or outline [UNVERIFIED list]), the handout orientation, the slide size, the header, footer, date and page number placeholders, the background and logos. Changes affect only handouts.
- **UI location:** View › Master Views › Handout Master.
- **Inputs/outputs:** Handout master part.
- **Edge cases:** Printing handouts uses this master (XCT-PRN-001).
- **OOXML mapping:** `p:handoutMasterIdLst` → `p:handoutMaster`.
- **Tier:** V2
- **Depends on:** DCK-MST-001, XCT-PRN-001

### DCK-MST-012 — Online themes and design suggestions
- **User task:** Get new themes or designs from the internet.
- **Behavior:** Not supported. Online theme galleries, cloud template stores and Designer need online services. Only themes and templates in the data folder (SHL-PRT-001) and the built-in set are available.
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** OUT (requires online services; violates the offline constraint)
- **Depends on:** DCK-MST-004

## Sources
- https://support.microsoft.com/en-us/office/use-multiple-slide-masters-in-one-presentation-dc684a1d-9d14-4ead-9bb5-2303d4fedba8
- https://support.microsoft.com/en-us/office/customize-a-slide-master-036d317b-3251-4237-8ddc-22f4668e2b56
- https://support.microsoft.com/en-us/office/edit-and-re-apply-a-slide-layout-6f4338f8-555f-49cf-9835-6209be3c7b48
- https://support.microsoft.com/en-us/powerpoint/copy-and-paste-a-slide-master-from-one-presentation-to-another
- https://support.microsoft.com/en-us/powerpoint/add-edit-or-remove-a-placeholder-on-a-slide-layout
- https://support.microsoft.com/en-us/powerpoint/use-multiple-themes-in-one-presentation
- https://support.microsoft.com/en-us/office/create-your-own-theme-in-powerpoint-83e68627-2c17-454a-9fd8-62deb81951a6
- https://support.microsoft.com/en-us/office/add-color-and-design-to-your-slides-with-themes-a54d6866-8c32-4fbc-b15d-6fcc4bd1edf6
- https://support.microsoft.com/en-us/powerpoint/create-or-delete-a-custom-theme-color
- https://support.microsoft.com/en-us/powerpoint/create-and-save-a-powerpoint-template
- https://support.microsoft.com/en-us/office/change-the-default-font-in-powerpoint-8e93c947-c160-4310-8070-afea7da78c33
- https://support.microsoft.com/en-us/powerpoint/change-the-fonts-in-a-presentation
- https://support.microsoft.com/en-us/office/create-or-change-a-presentation-s-handout-c86f1231-abfd-48de-8d76-807f668512d2
- https://support.microsoft.com/en-us/office/create-and-print-notes-pages-324b234d-83b6-4db1-8bb6-9ee5c934a76f
- https://support.microsoft.com/en-us/powerpoint/fix-broken-notes-pages-in-powerpoint
- https://support.microsoft.com/en-us/powerpoint/rename-a-slide-layout
- https://support.microsoft.com/en-us/powerpoint/change-the-color-of-hyperlink-text-throughout-a-presentation
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.slidemaster
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.textstyles
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.colormap
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.slidelayoutidlist
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.slidemasteridlist
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.notesmasteridlist
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.handoutmaster
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.theme
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.colorscheme
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.fontscheme
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.majorfont
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.formatscheme
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.dark1color
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.hyperlink
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.followedhyperlinkcolor
