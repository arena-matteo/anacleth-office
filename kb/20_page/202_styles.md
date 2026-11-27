---
id: PAG-STY
title: Page styles, themes and document defaults
app: page
tiers_present: [MVP, V1, V2]
related_files: [kb/20_page/201_text-and-paragraph.md, kb/20_page/200_ui-layout.md, kb/20_page/206_lists.md, kb/20_page/207_references.md, kb/20_page/210_file-io.md]
sources_count: 21
---

# Page styles, themes and document defaults

Styles are named sets of character and paragraph properties. They are the main formatting mechanism of Page: headings drive the Navigation pane (PAG-PAR-010), tables of contents (PAG-REF) and PDF bookmarks (XCT-PDF-003). The Styles pane layout and wireframe are in `200_ui-layout.md`.

Property resolution order, from lowest to highest priority:

1. Document defaults.
2. Table style (for text in tables).
3. Paragraph style, following its "based on" chain.
4. Character style (run style).
5. Direct formatting on the paragraph or run.

Toggle properties such as bold combine across levels rather than simply overriding [UNVERIFIED exact rule; it must be confirmed against ECMA-376 Part 1 before implementation].

### PAG-STY-001 — Style model and inheritance
- **User task:** Format a document consistently and change it in one place.
- **Behavior:**
  - Style types: paragraph, character, linked (paragraph and character), table, and list (numbering).
  - Each style has an internal ID, a display name, a type, an optional "based on" parent, a "following paragraph" style, and its properties.
  - Changing a style updates every paragraph and run using it, except where direct formatting overrides it.
  - A linked style applied to part of a paragraph acts as a character style.
- **UI location:** Styles gallery, Styles pane (PAG-UI).
- **Inputs/outputs:** Style definitions.
- **Edge cases:**
  - A "based on" cycle in a received file is broken at the first repeat [product decision].
  - A missing parent falls back to the document defaults.
  - Unknown style properties are preserved.
- **OOXML mapping:** `word/styles.xml` [UNVERIFIED part name] › `w:style` (`@w:type` paragraph | character | table | numbering, `@w:styleId`, `@w:default`, `@w:customStyle`) › `w:name`, `w:basedOn`, `w:next`, `w:link`, `w:pPr`, `w:rPr`; usage in `w:pPr/w:pStyle`, `w:rPr/w:rStyle`.
- **Tier:** MVP
- **Depends on:** PAG-TXT-014, PAG-PAR-009

### PAG-STY-002 — Document defaults
- **User task:** Set the base font and spacing for all text.
- **Behavior:** Default run and paragraph properties apply under all styles. Set As Default in the Font or Paragraph dialog asks whether the change applies to this document only, or to all documents based on the Normal template (PAG-STY-013). Changing the default font changes the Normal style and every style based on it.
- **UI location:** Font dialog and Paragraph dialog › Set As Default.
- **Inputs/outputs:** Document defaults.
- **Edge cases:** none
- **OOXML mapping:** `w:docDefaults` › `w:rPrDefault/w:rPr`, `w:pPrDefault/w:pPr`.
- **Tier:** MVP
- **Depends on:** PAG-STY-001

### PAG-STY-003 — Built-in styles
- **User task:** Use ready-made styles such as headings, titles and quotes.
- **Behavior:**
  - Built-in styles have fixed internal identities. Examples: Normal, Heading 1–9, Title, Subtitle, Quote, Intense Quote, List Paragraph, Caption, TOC 1–9, Header, Footer, Footnote Text, Hyperlink, and Table Grid [UNVERIFIED complete list].
  - Built-in styles not yet used in a document are "latent": they appear in lists with default definitions and become real when first used.
  - Display names are localized in the UI, and the stored identity stays constant (XCT-LOC-008).
- **UI location:** Styles gallery and pane.
- **Inputs/outputs:** Built-in style table (product data).
- **Edge cases:** Received files may name built-in styles in another language; matching must use the identity, not the display name [UNVERIFIED mechanism]. Localized display names ship with XCT-LOC-008 (V1); until then English names are shown.
- **OOXML mapping:** `w:latentStyles` (`w:lsdException` with `@w:name`, `@w:uiPriority`, `@w:semiHidden`, `@w:unhideWhenUsed`, `@w:qFormat`).
- **Tier:** MVP
- **Depends on:** PAG-STY-001

### PAG-STY-004 — Apply styles
- **User task:** Give text a style quickly.
- **Behavior:**
  - Click a style in the gallery or the Styles pane.
  - Keyboard shortcuts:
    - Ctrl+Shift+N applies Normal.
    - Ctrl+Alt+1, Ctrl+Alt+2 and Ctrl+Alt+3 apply Heading 1–3.
    - Ctrl+Shift+S opens the Apply Styles box, where a style name can be typed.
    - Ctrl+Alt+Shift+S opens the Styles pane.
  - A paragraph style applies to every paragraph in the selection. A character style applies to the selected text.
  - Pressing Enter at the end of a paragraph gives the new paragraph the "following paragraph" style.
- **UI location:** Home › Styles gallery; Styles pane; Apply Styles box.
- **Inputs/outputs:** `w:pStyle` / `w:rStyle`.
- **Edge cases:** Applying a paragraph style keeps the direct formatting. A known reference heuristic resets formatting that covers most of the paragraph [UNVERIFIED].
- **OOXML mapping:** `w:pPr/w:pStyle`, `w:rPr/w:rStyle`.
- **Tier:** MVP
- **Depends on:** PAG-STY-001

### PAG-STY-005 — Styles gallery
- **User task:** Keep frequently used styles one click away.
- **Behavior:** The gallery shows styles flagged as "primary", in priority order, with live preview on hover. Right-click a gallery style for Update [Style] to Match Selection, Modify, Rename [UNVERIFIED] and Remove from Style Gallery. Removing a style from the gallery does not delete it.
- **UI location:** Home › Styles group.
- **Inputs/outputs:** Style flags.
- **Edge cases:** none
- **OOXML mapping:** `w:qFormat` (primary style), `w:uiPriority`, `w:semiHidden`, `w:unhideWhenUsed`.
- **Tier:** MVP
- **Depends on:** PAG-STY-004

### PAG-STY-006 — Modify Style dialog
- **User task:** Change a style's definition.
- **Behavior:**
  - Properties section [UNVERIFIED field labels]: name, style type, based on, and style for following paragraph.
  - Formatting section: quick controls for font, size, bold/italic/underline, color, alignment, line spacing, spacing and indentation, with a preview and a description of the formatting.
  - A Format menu opens the Font, Paragraph, Tabs, Border, Language, Frame and Numbering sub-dialogs [UNVERIFIED list].
  - Check boxes: Add to the Styles gallery, and Automatically update.
  - Scope choice: "Only in this document" or "New documents based on this template".
  - On OK, all text using the style updates.
- **UI location:** Right-click a style › Modify; Styles pane menu.
- **Inputs/outputs:** Style definition.
- **Edge cases:** "Automatically update" redefines the style whenever text using it is formatted directly; it is off by default [UNVERIFIED default]. The type of a built-in style cannot be changed. The "New documents based on this template" scope ships with PAG-STY-013 (V1).
- **OOXML mapping:** `w:style` children; `w:autoRedefine`.
- **Tier:** MVP
- **Depends on:** PAG-STY-001

### PAG-STY-007 — Update style to match selection
- **User task:** Redefine a style from text formatted by hand.
- **Behavior:** Update [Style Name] to Match Selection copies the selection's formatting into the style, and all text using the style follows.
- **UI location:** Styles gallery or pane › right-click.
- **Inputs/outputs:** Style definition.
- **Edge cases:** A selection with mixed formatting uses the formatting at the start of the selection [UNVERIFIED].
- **OOXML mapping:** As PAG-STY-001.
- **Tier:** V1
- **Depends on:** PAG-STY-006

### PAG-STY-008 — Create a style from formatting
- **User task:** Save formatting as a new reusable style.
- **Behavior:** Create a Style (from the mini toolbar's Styles menu or the gallery's More menu) opens a short dialog for the name, with Modify to reach the full dialog (PAG-STY-006). The New Style button in the Styles pane opens the full dialog directly. New styles are added to the gallery.
- **UI location:** Mini toolbar › Styles › Create a Style; Styles gallery › More › Create a Style; Styles pane › New Style.
- **Inputs/outputs:** New `w:style` with `@w:customStyle="1"`.
- **Edge cases:** Duplicate names are rejected.
- **OOXML mapping:** `w:style/@w:customStyle`.
- **Tier:** V1
- **Depends on:** PAG-STY-006

### PAG-STY-009 — Styles pane
- **User task:** See, apply and manage all styles in the document.
- **Behavior:**
  - A docked pane lists styles with a type indicator (paragraph ¶, character a, linked). Clicking a style applies it, and a hover menu offers Update, Modify, Select All N Instances, and Delete.
  - Bottom check boxes: Show Preview and Disable Linked Styles [UNVERIFIED labels].
  - Buttons: New Style, Style Inspector (PAG-STY-011) and Manage Styles (PAG-STY-010).
  - Options sets the styles to show (for example Recommended, In use, In current document, All styles) and their sort order.
- **UI location:** Home › Styles › dialog launcher; Ctrl+Alt+Shift+S.
- **Inputs/outputs:** Pane state (per user).
- **Edge cases:** Deleting a style reassigns its text to the parent or to Normal. Built-in styles cannot be deleted.
- **OOXML mapping:** none (view)
- **Tier:** MVP
- **Depends on:** PAG-STY-004, PAG-UI-001

### PAG-STY-010 — Manage Styles and Organizer
- **User task:** Control which styles are recommended or restricted, and copy styles between documents.
- **Behavior:** Manage Styles has tabs for editing, recommending (priority and visibility), restricting (lock styles when formatting is restricted), and setting defaults. The Organizer copies, deletes and renames styles between the current document and another document or template.
- **UI location:** Styles pane › Manage Styles.
- **Inputs/outputs:** Style flags and copies.
- **Edge cases:** Copying a style that already exists asks before overwriting it.
- **OOXML mapping:** `w:locked`, `w:uiPriority`, `w:semiHidden`; `w:settings/w:documentProtection` for formatting restrictions [UNVERIFIED].
- **Tier:** V2
- **Depends on:** PAG-STY-009

### PAG-STY-011 — Style Inspector and Reveal Formatting
- **User task:** Find out why text looks the way it does.
- **Behavior:** Style Inspector shows the paragraph and character style of the selection, plus direct formatting at each level, with buttons to clear each. Reveal Formatting (Shift+F1) lists the effective font, paragraph and section properties, and can compare two selections.
- **UI location:** Styles pane › Style Inspector; Shift+F1.
- **Inputs/outputs:** Read-only report plus clear actions.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** PAG-STY-009

### PAG-STY-012 — Document themes in Page
- **User task:** Change the look of the whole document by switching colors and fonts.
- **Behavior:**
  - A theme defines a color set, a font set (headings and body) and an effects set.
  - Styles and formatting that refer to theme colors or fonts update when the theme changes.
  - Design › Themes, Colors, Fonts and Effects apply built-in or custom sets. Customize Colors and Customize Fonts create named sets.
  - Save Current Theme writes a theme file to the data folder.
  - Set as Default makes the current choices the default for new documents.
  - The same theme model is shared with Grid (GRD-FMT-017/018) and Deck (DCK-MST).
- **UI location:** Design › Document Formatting group.
- **Inputs/outputs:** Theme part.
- **Edge cases:** Built-in theme content (names, palettes, font pairings) must be the product's own; the reference's themes are not reproduced [IP hygiene]. Received themes are used as stored.
- **OOXML mapping:** `word/theme/theme1.xml` (`a:theme`, `a:clrScheme`, `a:fontScheme`, `a:fmtScheme`); `w:themeFontLang` in settings; theme references in `w:rFonts/@w:asciiTheme`, `w:color/@w:themeColor`.
- **Tier:** V1
- **Depends on:** GRD-FMT-017, PAG-STY-001

### PAG-STY-013 — Normal template and attached templates
- **User task:** Make new documents start with the user's preferred styles.
- **Behavior:**
  - The reference starts new documents from a per-user "Normal" template that holds default styles and customizations.
  - Page keeps its equivalent template inside the portable data folder (SHL-PRT-001). Changes saved with "New documents based on this template" update that file.
  - Documents created from other templates (`.dotx`, SHL-LCH-007) record the attached template name. The name is preserved and is not used for automatic style updates.
- **UI location:** Modify Style dialog scope option; Set As Default.
- **Inputs/outputs:** Template file in the data folder.
- **Edge cases:**
  - A read-only or corrupt template falls back to the built-in defaults and shows a warning.
  - Macro templates (`.dotm`) are opened without macros (GRD-IO-004 analogue in PAG-IO).
- **OOXML mapping:** `w:settings/w:attachedTemplate`.
- **Tier:** V1
- **Depends on:** SHL-PRT-001, SHL-LCH-007

### PAG-STY-014 — Style sets and paragraph spacing presets
- **User task:** Restyle the whole document in one click.
- **Behavior:** Design › Document Formatting shows style sets: bundles of definitions for Normal, headings, title and others. Paragraph Spacing presets (for example No Paragraph Space) change the spacing defaults of the style set. Choosing the style set's default entry undoes this.
- **UI location:** Design › Document Formatting; Design › Paragraph Spacing.
- **Inputs/outputs:** Style definitions.
- **Edge cases:** Style-set content must be the product's own [IP hygiene].
- **OOXML mapping:** Rewrites `w:style` and `w:docDefaults` (no separate style-set part) [UNVERIFIED].
- **Tier:** V2
- **Depends on:** PAG-STY-006, PAG-STY-012

## Sources
- https://support.microsoft.com/en-us/office/customize-or-create-new-styles-d38d6e47-f6fc-48eb-a607-1eb120dec563
- https://support.microsoft.com/en-us/word/add-and-remove-styles-from-the-quick-styles-gallery
- https://support.microsoft.com/en-us/office/foundations-experiences/change-a-theme-and-make-it-the-default-in-word-or-excel
- https://support.microsoft.com/en-au/office/change-the-default-settings-for-new-documents-430b4132-e129-46e4-97d2-19c326352c7f
- https://support.microsoft.com/en-us/word/change-the-normal-template-normal-dotm
- https://support.microsoft.com/en-us/word/change-the-default-font-in-word
- https://support.microsoft.com/en-us/word/change-the-line-spacing-in-word
- https://support.microsoft.com/en-us/accessibility/word/keyboard-shortcuts-in-word
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.style
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.stylevalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.basedon
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.nextparagraphstyle
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.linkedstyle
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.autoredefine
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.primarystyle
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.uipriority
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.docdefaults
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.latentstyles
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.locked
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.attachedtemplate
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.themefontlanguages
