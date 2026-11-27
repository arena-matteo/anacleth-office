---
id: PAG-TXT
title: Page text entry, character and paragraph formatting
app: page
tiers_present: [MVP, V1, V2]
related_files: [kb/20_page/200_ui-layout.md, kb/20_page/202_styles.md, kb/20_page/203_page-layout-sections.md, kb/20_page/209_shortcuts.md, kb/40_cross-cutting.md]
sources_count: 29
---

# Page text entry, character and paragraph formatting

A Page document is a sequence of block items (paragraphs and tables) inside sections. A paragraph holds runs, and each run is text with one set of character properties. Formatting comes from three layers, applied in order: document defaults, styles (`kb/20_page/202_styles.md`), then direct formatting on the paragraph or run. This file covers direct formatting and the editing basics. Lists are in `206_lists.md`, page geometry in `203_page-layout-sections.md`.

**Planner note:** the layout engine (line breaking, justification, hyphenation, widow/orphan control, tab stops, keep-together rules, pagination) is the hardest part of Page. Fidelity with documents from the reference depends on matching its line-breaking and font metrics, which cannot be exact without the same fonts (XCT-FNT-002). Units in WordprocessingML: font size in half-points (`w:sz`), most lengths in twentieths of a point (twips). Whether to build or adopt a text-layout and shaping library is an open question.

## Text entry and editing

### PAG-TXT-001 — Typing and the paragraph model
- **User task:** Write and edit text.
- **Behavior:** Typing inserts characters at the insertion point using the formatting of the preceding character. Enter ends a paragraph and starts a new one with the next style (PAG-STY). Shift+Enter inserts a line break within the paragraph. Backspace and Delete remove characters; Ctrl+Backspace removes the word to the left. Insert/overtype mode is off by default [UNVERIFIED default]. Text is stored as Unicode and shaped for complex scripts (XCT-LOC-006).
- **UI location:** Document canvas.
- **Inputs/outputs:** Paragraphs and runs.
- **Edge cases:** A paragraph mark carries its own character properties, which affect the empty last line. Pasting text with line breaks creates paragraphs.
- **OOXML mapping:** `w:body` › `w:p` › `w:r` › `w:t` (with `xml:space="preserve"` for spaces); `w:br` (`@w:type` page | column | textWrapping).
- **Tier:** MVP
- **Depends on:** XCT-UND-001

### PAG-TXT-002 — Cursor movement and selection
- **User task:** Move through and select text with the keyboard and mouse.
- **Behavior:** Arrow keys move by character and line; Ctrl+Left/Right by word; Ctrl+Up/Down by paragraph; Home/End to the line's start or end; Ctrl+Home/End to the document's start or end. Shift extends any movement; Ctrl+Shift+Up/Down extends to the paragraph's start or end. Double-click selects a word, triple-click a paragraph. F8 repeatedly extends the selection to word, sentence, paragraph, section and document. Ctrl+A selects all. Alt+drag makes a block (column) selection [UNVERIFIED in fetched sources]. Ctrl+G opens Go To (page, section, line, bookmark, footnote, table, comment, graphic).
- **UI location:** Document canvas.
- **Inputs/outputs:** Selection (possibly multiple ranges with Ctrl+click [UNVERIFIED]).
- **Edge cases:** Selection across a table boundary selects whole rows.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-TXT-001, XCT-ACC-001

### PAG-TXT-003 — Show/hide formatting marks
- **User task:** See spaces, tabs, paragraph marks and other hidden characters.
- **Behavior:** The Show/Hide ¶ toggle displays paragraph marks, tab arrows, space dots, line-break marks, hidden text with a dotted underline, optional hyphens and object anchors. A settings page selects marks that are always shown regardless of the toggle.
- **UI location:** Home › Paragraph › Show/Hide ¶; Settings › Display.
- **Inputs/outputs:** View flag (not saved in the document).
- **Edge cases:** Marks never print.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-TXT-001

### PAG-TXT-004 — Symbols and special characters
- **User task:** Insert characters not on the keyboard.
- **Behavior:**
  - The Symbol dialog has a Symbols tab (font, Unicode subset, character grid, character code entry, recently used) and a Special Characters tab: em dash, en dash, nonbreaking hyphen, optional hyphen, nonbreaking space, copyright, registered, trademark and others.
  - Keyboard: nonbreaking space Ctrl+Shift+Space; em dash Ctrl+Alt+keypad minus; en dash Ctrl+keypad minus; optional hyphen Ctrl+Alt+minus [UNVERIFIED: the hyphenation page lists Ctrl+Shift+Hyphen]; nonbreaking hyphen Shift+Alt+minus [UNVERIFIED: commonly Ctrl+Shift+minus]; Unicode hex code then Alt+X.
- **UI location:** Insert › Symbols › Symbol › More Symbols.
- **Inputs/outputs:** Characters.
- **Edge cases:** Symbol-font characters (`w:sym`) render only when the font is present; otherwise a substitute glyph is shown and the character is preserved.
- **OOXML mapping:** `w:sym` (`@w:font`, `@w:char`), `w:noBreakHyphen`, `w:softHyphen`; nonbreaking space as U+00A0 in `w:t`.
- **Tier:** V1
- **Depends on:** PAG-TXT-001, XCT-FNT-001

### PAG-TXT-005 — Find, replace and Navigation pane search
- **User task:** Locate and change text throughout a document.
- **Behavior:**
  - Ctrl+F opens the Navigation pane search box. It highlights all matches and lists them in context; arrows step through matches.
  - Ctrl+H opens Find and Replace (tabs Find, Replace, Go To). More options: match case, find whole words only, use wildcards, sounds like, find all word forms, match prefix, match suffix, ignore punctuation, ignore white space [UNVERIFIED full list]; Format (find text with given font, paragraph or style formatting); Special (paragraph mark, tab, page break, any character, any digit, and others).
  - Wildcards use their own operator set (`?`, `*`, `[ ]`, `{n,m}`, `< >`, `@`, groups with `\n` back-references); a backslash escapes an operator.
- **UI location:** Home › Editing › Find / Replace; View › Navigation Pane.
- **Inputs/outputs:** Matches; replacements.
- **Edge cases:** "Sounds like" and "Find all word forms" need language data and are V2. Replace All is one undo step. Wildcards and the Special menu ship with XCT-FND-002 (V1).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-FND-001

### PAG-TXT-006 — Language of text
- **User task:** Mark text as being in a given language for proofing.
- **Behavior:** Each run carries a language tag. Typing uses the keyboard's input language [UNVERIFIED reference behavior]. Review › Language › Set Proofing Language sets it for the selection and offers "Do not check spelling or grammar". Spelling uses the tag to choose a dictionary (XCT-SPL-001).
- **UI location:** Review › Language; status bar language indicator.
- **Inputs/outputs:** Run language.
- **Edge cases:** Languages without an installed dictionary are flagged as "not available" and not checked.
- **OOXML mapping:** `w:rPr/w:lang` (`@w:val`, `@w:eastAsia`, `@w:bidi`); `w:noProof`.
- **Tier:** V1
- **Depends on:** XCT-SPL-001

## Character formatting

### PAG-TXT-007 — Font face and size
- **User task:** Choose the typeface and size of text.
- **Behavior:** Font and size boxes on the Home tab and the mini toolbar; typing a size accepts half-point steps from 1 to 1638 [UNVERIFIED range]. Ctrl+] and Ctrl+[ grow or shrink by 1 point; Ctrl+Shift+> and Ctrl+Shift+< step through the size list. Theme fonts (headings and body) appear first and follow theme changes (PAG-STY).
- **UI location:** Home › Font; Font dialog (PAG-TXT-014).
- **Inputs/outputs:** Run font slots: ASCII, high ANSI, East Asian, complex script; size and complex-script size.
- **Edge cases:** Missing fonts are substituted and keep their name (XCT-FNT-002). A selection with mixed fonts shows an empty box.
- **OOXML mapping:** `w:rPr/w:rFonts` (`@w:ascii`, `@w:hAnsi`, `@w:eastAsia`, `@w:cs`, `@w:asciiTheme`…), `w:sz`, `w:szCs` (half-points).
- **Tier:** MVP
- **Depends on:** XCT-FNT-001, XCT-FNT-002

### PAG-TXT-008 — Bold, italic and underline
- **User task:** Emphasize text.
- **Behavior:** Toggles Bold (Ctrl+B), Italic (Ctrl+I) and Underline (Ctrl+U). Underline styles: single, words only (Ctrl+Shift+W), double (Ctrl+Shift+D), thick, dotted, dashed, dot-dash, wave, and their heavy and long variants, with an underline color.
- **UI location:** Home › Font; Font dialog › Underline style and color.
- **Inputs/outputs:** Run properties.
- **Edge cases:** Toggling on a mixed selection applies the property to all. Bold applied by a style and toggled off directly is stored as an explicit "off".
- **OOXML mapping:** `w:b`, `w:bCs`, `w:i`, `w:iCs`, `w:u` (`@w:val` single | words | double | thick | dotted | dottedHeavy | dash | dashedHeavy | dashLong | dashLongHeavy | dotDash | dashDotHeavy | dotDotDash | dashDotDotHeavy | wave | wavyHeavy | wavyDouble | none; `@w:color`).
- **Tier:** MVP
- **Depends on:** PAG-TXT-001

### PAG-TXT-009 — Strikethrough, superscript and subscript
- **User task:** Mark deletions, write exponents and chemical formulas.
- **Behavior:** Strikethrough and double strikethrough (Font dialog; the ribbon button toggles single). Superscript (Ctrl+Shift++) and subscript (Ctrl+Shift+- per the shortcut page [UNVERIFIED: commonly Ctrl+=]) raise or lower the text and reduce its size. Position (raised/lowered by points) moves text without resizing (PAG-TXT-012).
- **UI location:** Home › Font; Font dialog › Effects.
- **Inputs/outputs:** Run properties.
- **Edge cases:** Superscript and subscript are mutually exclusive.
- **OOXML mapping:** `w:strike`, `w:dstrike`, `w:vertAlign` (`@w:val` baseline | superscript | subscript).
- **Tier:** MVP
- **Depends on:** PAG-TXT-008

### PAG-TXT-010 — Font color, highlight and character shading
- **User task:** Color text or mark it like a highlighter pen.
- **Behavior:** Font Color offers Automatic, theme colors, standard colors and More Colors (custom RGB). Text Highlight Color applies one of a fixed palette of highlight colors to a selection, or acts as a sticky "pen" until Esc or Stop Highlighting; No Color removes it. Character shading is a separate fill (from Borders and Shading).
- **UI location:** Home › Font › Font Color, Text Highlight Color.
- **Inputs/outputs:** Run properties.
- **Edge cases:** "Automatic" text color is black on light backgrounds and white on dark shading. Highlights use a closed color list (no custom colors).
- **OOXML mapping:** `w:color` (`@w:val` hex or auto, `@w:themeColor`), `w:highlight` (`@w:val` named color), `w:shd` on the run.
- **Tier:** MVP
- **Depends on:** PAG-TXT-008

### PAG-TXT-011 — Capitalization effects and hidden text
- **User task:** Display text in capitals or hide it without retyping.
- **Behavior:** Small Caps (Ctrl+Shift+K) shows lowercase letters as reduced capitals; All Caps (Ctrl+Shift+A) shows them as capitals; neither changes digits, punctuation or existing capitals, and the stored text is unchanged. Hidden (Ctrl+Shift+H) hides text unless formatting marks are shown; hidden text is not printed by default.
- **UI location:** Font dialog › Effects.
- **Inputs/outputs:** Run properties.
- **Edge cases:** Find matches the stored letters, not the displayed caps.
- **OOXML mapping:** `w:smallCaps`, `w:caps`, `w:vanish`.
- **Tier:** V1
- **Depends on:** PAG-TXT-008

### PAG-TXT-012 — Character spacing, scale, position and kerning
- **User task:** Fine-tune letter spacing for titles or fitting.
- **Behavior:** Scale (horizontal stretch in percent), Spacing (expanded or condensed by points), Position (raised or lowered by points), and "Kerning for fonts" from a given size. Advanced typography (ligatures, number forms, stylistic sets) is V2.
- **UI location:** Font dialog › Advanced tab [UNVERIFIED tab and field labels].
- **Inputs/outputs:** Run properties.
- **Edge cases:** Kerning requires font kerning tables.
- **OOXML mapping:** `w:w` (scale), `w:spacing` (in a run: twips), `w:position` (half-points), `w:kern` (half-points threshold); `w14:ligatures` and similar extensions [UNVERIFIED names].
- **Tier:** V2
- **Depends on:** PAG-TXT-007

### PAG-TXT-013 — Change Case
- **User task:** Convert the capitalization of existing text.
- **Behavior:** Change Case offers Sentence case, lowercase, UPPERCASE, Capitalize Each Word and tOGGLE cASE, and rewrites the stored characters. Shift+F3 cycles lowercase, UPPERCASE and capitalize-each-word.
- **UI location:** Home › Font › Change Case.
- **Inputs/outputs:** Text change (undoable).
- **Edge cases:** Locale-specific case rules (for example Turkish dotted i) follow the text's language tag (PAG-TXT-006) [product decision].
- **OOXML mapping:** none (stored as changed text)
- **Tier:** V1
- **Depends on:** PAG-TXT-001

### PAG-TXT-014 — Font dialog
- **User task:** Set all character properties in one place and preview them.
- **Behavior:** Opened with Ctrl+D or Ctrl+Shift+F, or the Font group launcher. Font tab: font, style, size, font color, underline style and color, effects (strikethrough, double strikethrough, superscript, subscript, small caps, all caps, hidden), preview. Advanced tab: PAG-TXT-012. Set As Default [UNVERIFIED label] writes the document defaults (PAG-STY). Text Effects (outline, shadow, reflection, glow) is V2.
- **UI location:** Home › Font › dialog launcher.
- **Inputs/outputs:** Run properties.
- **Edge cases:** Mixed selections show indeterminate check boxes.
- **OOXML mapping:** As PAG-TXT-007…012.
- **Tier:** MVP
- **Depends on:** PAG-TXT-007, PAG-TXT-008, PAG-TXT-009

### PAG-TXT-015 — Text effects
- **User task:** Make titles stand out with outline, shadow, glow or reflection.
- **Behavior:** Gallery of preset effects plus separate Outline, Shadow, Reflection and Glow options; legacy effects Emboss, Engrave (imprint) and outline.
- **UI location:** Home › Font › Text Effects [UNVERIFIED label].
- **Inputs/outputs:** Run properties.
- **Edge cases:** Unsupported effects are preserved and rendered as plain text.
- **OOXML mapping:** `w:outline`, `w:emboss`, `w:imprint`, `w:effect` (legacy animation); `w14:` extension elements for glow, shadow and reflection [UNVERIFIED names].
- **Tier:** V2
- **Depends on:** PAG-TXT-014

### PAG-TXT-016 — Copy formatting and clear formatting
- **User task:** Reuse formatting or remove it.
- **Behavior:** Format Painter copies the formatting of the selection to the next selection (double-click keeps it active). Ctrl+Alt+C / Ctrl+Alt+V copy and paste character formatting. Ctrl+Space removes direct character formatting; Ctrl+Q removes direct paragraph formatting; Clear All Formatting removes both and applies Normal style.
- **UI location:** Home › Clipboard › Format Painter; Home › Font › Clear All Formatting.
- **Inputs/outputs:** Run and paragraph properties.
- **Edge cases:** Clear formatting keeps highlight [UNVERIFIED].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-TXT-014, PAG-PAR-009

## Paragraph formatting

### PAG-PAR-001 — Alignment
- **User task:** Align paragraphs.
- **Behavior:** Left (Ctrl+L), Center (Ctrl+E), Right (Ctrl+R), Justify (Ctrl+J). Justified text stretches lines to both margins except the paragraph's last line. Distributed alignment (also stretching the last line) and Arabic kashida variants are V2.
- **UI location:** Home › Paragraph; Paragraph dialog › Indents and Spacing › Alignment.
- **Inputs/outputs:** Paragraph property.
- **Edge cases:** In right-to-left paragraphs, "left" and "right" swap meaning (start/end) [UNVERIFIED for transitional files].
- **OOXML mapping:** `w:pPr/w:jc` (`@w:val` left | start | center | right | end | both | distribute | kashida variants | thaiDistribute).
- **Tier:** MVP
- **Depends on:** PAG-TXT-001

### PAG-PAR-002 — Indents
- **User task:** Indent paragraphs or their first lines.
- **Behavior:** Left and right indents; Special: none, First line, or Hanging, each with "By". Ctrl+M / Ctrl+Shift+M increase or decrease the left indent; Ctrl+T / Ctrl+Shift+T create or remove a hanging indent. Mirror indents turns left/right into inside/outside for facing pages (mirror indents: V2). Increase/Decrease Indent buttons step by the default tab stop [UNVERIFIED step].
- **UI location:** Home or Layout › Paragraph; Paragraph dialog; ruler indent markers.
- **Inputs/outputs:** Paragraph property.
- **Edge cases:** Negative indents extend into the margin.
- **OOXML mapping:** `w:ind` (`@w:left`/`@w:start`, `@w:right`/`@w:end`, `@w:firstLine`, `@w:hanging`, character-unit variants); `w:mirrorIndents`.
- **Tier:** MVP
- **Depends on:** PAG-PAR-001

### PAG-PAR-003 — Spacing before and after paragraphs
- **User task:** Control vertical space between paragraphs.
- **Behavior:** Before and After in points (or Auto). "Don't add space between paragraphs of the same style" suppresses it between like paragraphs. (The reference's Ctrl+0 is 100% zoom, not a spacing command.) Design › Paragraph Spacing presets change the style set (PAG-STY).
- **UI location:** Layout › Paragraph › Spacing; Paragraph dialog; Home › Line and Paragraph Spacing.
- **Inputs/outputs:** Paragraph property.
- **Edge cases:** Space before is suppressed at the top of a page in some compatibility modes [UNVERIFIED].
- **OOXML mapping:** `w:spacing` (`@w:before`, `@w:after`, `@w:beforeAutospacing`, `@w:afterAutospacing`), `w:contextualSpacing`.
- **Tier:** MVP
- **Depends on:** PAG-PAR-001

### PAG-PAR-004 — Line spacing
- **User task:** Set the distance between lines.
- **Behavior:** Single, 1.5 lines, Double (Ctrl+1, Ctrl+5, Ctrl+2), At least (minimum points that grow to fit the largest font or graphic), Exactly (fixed points; larger content is clipped), Multiple (factor, for example 1.15).
- **UI location:** Home › Paragraph › Line and Paragraph Spacing; Paragraph dialog.
- **Inputs/outputs:** Paragraph property.
- **Edge cases:** "Exactly" clips tall inline images.
- **OOXML mapping:** `w:spacing` (`@w:line`, `@w:lineRule` auto | exact | atLeast; auto is in 240ths of a line).
- **Tier:** MVP
- **Depends on:** PAG-PAR-001

### PAG-PAR-005 — Pagination controls
- **User task:** Keep related text together across pages.
- **Behavior:** Widow/Orphan control (on by default) keeps at least two lines of a paragraph at the top and bottom of a page. Keep with next prevents a page break between this paragraph and the next (headings use it). Keep lines together prevents a break inside the paragraph. Page break before starts the paragraph on a new page. Formatting exceptions: Suppress line numbers and Don't hyphenate.
- **UI location:** Paragraph dialog › Line and Page Breaks.
- **Inputs/outputs:** Paragraph properties.
- **Edge cases:** A chain of keep-with-next paragraphs longer than a page is broken anyway. An unintended "page break before" causes a blank-looking page.
- **OOXML mapping:** `w:widowControl`, `w:keepNext`, `w:keepLines`, `w:pageBreakBefore`, `w:suppressLineNumbers`, `w:suppressAutoHyphens`.
- **Tier:** MVP
- **Depends on:** PAG-PAR-001

### PAG-PAR-006 — Tab stops and leaders
- **User task:** Line up text in columns within a line.
- **Behavior:** Custom tab stops have a position, an alignment (left, center, right, decimal, bar) and a leader (none, dots, hyphens, underline, and others). Decimal tabs align on the decimal separator. Bar tabs draw a vertical line and do not position text. Default tab stops repeat at a document-wide interval. Tabs dialog: set, clear, clear all. Tab stops can be added and dragged on the ruler.
- **UI location:** Paragraph dialog › Tabs; ruler.
- **Inputs/outputs:** Paragraph tab list.
- **Edge cases:** Tabs inherited from a style are removed with a "clear" tab entry. Decimal tabs align only on the decimal point character. Center and right alignment values were confirmed in the file format only [UNVERIFIED in the fetched help pages].
- **OOXML mapping:** `w:tabs/w:tab` (`@w:val` left | start | center | right | end | decimal | bar | num | clear; `@w:leader` none | dot | hyphen | underscore | heavy | middleDot; `@w:pos`); `w:settings/w:defaultTabStop`.
- **Tier:** MVP
- **Depends on:** PAG-PAR-002

### PAG-PAR-007 — Paragraph borders and shading
- **User task:** Box or shade a paragraph, or draw a separator line.
- **Behavior:** Borders (top, bottom, left, right, between, bar) with style, color and width, and paragraph shading, via the Borders menu and the Borders and Shading dialog. Typing three hyphens (and similar characters) then Enter creates a bottom border through AutoFormat As You Type, which can be turned off (XCT-SPL-002).
- **UI location:** Home › Paragraph › Borders; Borders and Shading dialog.
- **Inputs/outputs:** Paragraph properties.
- **Edge cases:** Adjacent paragraphs with identical borders share one box.
- **OOXML mapping:** `w:pBdr` (`w:top`, `w:bottom`, `w:left`, `w:right`, `w:between`, `w:bar`), `w:shd`.
- **Tier:** V1
- **Depends on:** PAG-PAR-001, XCT-SPL-002

### PAG-PAR-008 — Drop cap
- **User task:** Start a section with a large initial letter.
- **Behavior:** Insert › Drop Cap: None, Dropped (inside the paragraph), or In margin. Options: font, lines to drop, distance from text.
- **UI location:** Insert › Text › Drop Cap.
- **Inputs/outputs:** A frame paragraph holding the letter.
- **Edge cases:** Only visible in print layout.
- **OOXML mapping:** `w:framePr` (`@w:dropCap` none | drop | margin, `@w:lines`, `@w:hSpace`).
- **Tier:** V2
- **Depends on:** PAG-PAR-001

### PAG-PAR-009 — Paragraph dialog
- **User task:** Set all paragraph properties with a preview.
- **Behavior:** Tabs: Indents and Spacing (General: alignment, outline level, collapsed by default; Indentation; Spacing), Line and Page Breaks (PAG-PAR-005), plus a Tabs button (PAG-PAR-006) and Set As Default [UNVERIFIED label]. A preview shows the effect.
- **UI location:** Home or Layout › Paragraph › dialog launcher.
- **Inputs/outputs:** Paragraph properties.
- **Edge cases:** Mixed selections show empty fields; unchanged fields stay mixed.
- **OOXML mapping:** As PAG-PAR-001…006, `w:outlineLvl`.
- **Tier:** MVP
- **Depends on:** PAG-PAR-001, PAG-PAR-002, PAG-PAR-003, PAG-PAR-004

The Paragraph dialog wireframe is in `kb/20_page/200_ui-layout.md` (PAG-UI-012).

### PAG-PAR-010 — Outline level and collapsible headings
- **User task:** Make a paragraph appear as a heading in the Navigation pane and outline, and fold sections.
- **Behavior:** Outline level (Body Text or Level 1–9) is usually set by heading styles; it can be set directly. Headings show a collapse triangle; "Collapsed by default" stores the folded state.
- **UI location:** Paragraph dialog › Outline level; heading gutter triangle.
- **Inputs/outputs:** Paragraph property.
- **Edge cases:** Collapsing is view-only and does not affect print.
- **OOXML mapping:** `w:outlineLvl` (`@w:val` 0–8; 9 = body text [UNVERIFIED]); collapsed state in `w15:collapsed` [UNVERIFIED].
- **Tier:** V1
- **Depends on:** PAG-PAR-009

### PAG-PAR-011 — Hyphenation
- **User task:** Reduce ragged edges by hyphenating words.
- **Behavior:** Hyphenation None, Automatic (document setting) or Manual (dialog suggests break points word by word). Options: hyphenation zone, limit consecutive hyphens, and hyphenate words in CAPS [UNVERIFIED label; the file setting exists]. Paragraphs can opt out (Don't hyphenate, PAG-PAR-005). Optional hyphens are inserted by hand (PAG-TXT-004).
- **UI location:** Layout › Page Setup › Hyphenation.
- **Inputs/outputs:** Document settings; soft hyphens.
- **Edge cases:** Needs offline hyphenation patterns per language (licensing, see open questions); without patterns, text is not hyphenated and documents reflow.
- **OOXML mapping:** `w:settings/w:autoHyphenation`, `w:hyphenationZone`, `w:consecutiveHyphenLimit`, `w:doNotHyphenateCaps`; `w:pPr/w:suppressAutoHyphens`.
- **Tier:** V2
- **Depends on:** PAG-PAR-005, PAG-TXT-006

### PAG-PAR-012 — Paragraph direction
- **User task:** Write right-to-left paragraphs (Arabic, Hebrew).
- **Behavior:** Left-to-right / Right-to-left text direction buttons set the paragraph direction, which mirrors alignment and indents. Available when a right-to-left language is enabled.
- **UI location:** Home › Paragraph (when enabled).
- **Inputs/outputs:** Paragraph property.
- **Edge cases:** Mixed-direction text inside a paragraph follows the Unicode bidirectional algorithm.
- **OOXML mapping:** `w:pPr/w:bidi`; `w:rPr/w:rtl`.
- **Tier:** V1
- **Depends on:** XCT-LOC-006, PAG-PAR-001

## Sources
- https://support.microsoft.com/en-us/accessibility/word/keyboard-shortcuts-in-word
- https://support.microsoft.com/en-us/word/word-for-new-users
- https://support.microsoft.com/en-us/office/format-text-as-superscript-or-subscript-in-word-507cdffd-8169-4872-96ec-909ea5888dc6
- https://support.microsoft.com/en-gb/word/apply-or-remove-strikethrough-text-formatting
- https://support.microsoft.com/en-us/word/change-the-capitalization-or-case-of-text
- https://support.microsoft.com/en-us/word/change-the-font-color-in-a-word-document
- https://support.microsoft.com/en-us/word/apply-or-remove-highlighting
- https://support.microsoft.com/en-us/word/adjust-indents-and-spacing-in-word
- https://support.microsoft.com/en-us/office/adjust-indents-and-spacing-36239d98-14c5-411e-a880-1ddf25d65cd6
- https://support.microsoft.com/en-us/word/change-the-line-spacing-in-word
- https://support.microsoft.com/en-us/word/line-and-page-breaks
- https://support.microsoft.com/en-us/office/insert-or-add-tab-stops-06969e0f-2c81-4fe0-8df5-88f18087a8e0
- https://support.microsoft.com/en-us/office/show-dots-or-leaders-between-tabs-c80b62d0-2244-4078-95bd-8c82f91440ba
- https://support.microsoft.com/en-us/word/align-text-left-or-right-center-text-or-justify-text-on-a-page
- https://support.microsoft.com/en-us/word/insert-a-drop-cap
- https://support.microsoft.com/en-us/word/control-hyphenation
- https://support.microsoft.com/en-US/Word/insert-a-symbol-1
- https://support.microsoft.com/en-us/office/show-or-hide-tab-marks-in-word-84a53213-5d02-404a-b022-09cae1a3958b
- https://support.microsoft.com/en-us/word/find-text-in-a-document
- https://support.microsoft.com/en-us/office/use-the-navigation-pane-in-word-394787be-bca7-459b-894e-3f8511515e55
- https://support.microsoft.com/en-au/office/find-and-replace-text-bfe54275-b7c7-4d0f-904d-a2f38d322268
- https://support.microsoft.com/en-us/word/insert-a-horizontal-line
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.paragraph
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.run
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.underlinevalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.justificationvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.linespacingrulevalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.tabstopvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.tabstopleadercharvalues
