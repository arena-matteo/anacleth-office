---
id: PAG-LST
title: Page bulleted, numbered and multilevel lists
app: page
tiers_present: [MVP, V1, V2]
related_files: [kb/20_page/201_text-and-paragraph.md, kb/20_page/202_styles.md, kb/20_page/207_references.md, kb/30_deck/303_text-shapes-images.md, kb/40_cross-cutting.md]
sources_count: 30
---

# Page bulleted, numbered and multilevel lists

A list is a set of paragraphs that share a numbering definition. Each paragraph names the list it belongs to and its level (0–8). The numbering definition describes each of up to nine levels: the number style, the template text (for example "%1." or "%1.%2"), start value, alignment, indents and the character after the number. Several list instances can share one abstract definition and differ only in overrides such as the restart value. Numbers are computed during layout, never stored as text.

**Planner note:** list numbering must be calculated across the whole document, in reading order, including tables and text boxes. The rules for when numbering continues or restarts across non-list paragraphs are subtle, and they must match the reference to avoid wrong numbers in received documents. Deck uses a simpler per-paragraph bullet model (`kb/30_deck/303_text-shapes-images.md`).

### PAG-LST-001 — Create bulleted and numbered lists
- **User task:** Make a list of items.
- **Behavior:**
  - The Bullets and Numbering buttons turn the selected paragraphs into a list, or remove it. Their drop-downs show a library of bullet characters or number formats and a "recently used" area.
  - Enter adds the next item. Enter on an empty item ends the list.
  - Tab on an item demotes it one level; Shift+Tab promotes it [UNVERIFIED]. Backspace at the start of an item removes the number first, then the indent [UNVERIFIED].
- **UI location:** Home › Paragraph › Bullets, Numbering.
- **Inputs/outputs:** Paragraph numbering properties.
- **Edge cases:** Applying numbering to paragraphs in different lists merges them into one list [UNVERIFIED]. Selecting a number selects all numbers of that list level for formatting.
- **OOXML mapping:** `w:pPr/w:numPr` (`w:ilvl/@w:val`, `w:numId/@w:val`) → `word/numbering.xml` [UNVERIFIED part name] `w:numbering` › `w:num` (`@w:numId`, `w:abstractNumId`) › `w:abstractNum` (`@w:abstractNumId`).
- **Tier:** MVP
- **Depends on:** PAG-PAR-002

### PAG-LST-002 — Automatic lists while typing
- **User task:** Start a list just by typing "1." or "*".
- **Behavior:** When AutoFormat As You Type is on, typing "1." or "*" followed by a space or tab at the start of a paragraph converts the paragraph into a numbered or bulleted list. The AutoCorrect options button offers to undo the conversion or stop doing it. Undo (Ctrl+Z) reverts the conversion [UNVERIFIED trigger patterns].
- **UI location:** Automatic; AutoCorrect Options › AutoFormat As You Type.
- **Inputs/outputs:** List properties.
- **Edge cases:** The feature can be turned off (XCT-SPL-002).
- **OOXML mapping:** As PAG-LST-001.
- **Tier:** V1
- **Depends on:** PAG-LST-001, XCT-SPL-002

### PAG-LST-003 — Restart, continue and set numbering value
- **User task:** Fix numbering that starts or continues incorrectly.
- **Behavior:** Right-clicking a number offers:
  - Restart at 1: start a new list from this item.
  - Continue Numbering: join the previous list.
  - Set Numbering Value: start a new list at a given value, or continue from the previous list and advance (skip) numbers.

  These commands are preferred to typing numbers by hand.
- **UI location:** Context menu on a list number; Numbering drop-down › Set Numbering Value.
- **Inputs/outputs:** New list instance or override.
- **Edge cases:** Restarting creates a new list instance that shares the abstract definition.
- **OOXML mapping:** New `w:num` with `w:lvlOverride` (`@w:ilvl`) › `w:startOverride/@w:val`.
- **Tier:** MVP
- **Depends on:** PAG-LST-001

### PAG-LST-004 — Define new bullet
- **User task:** Use a custom bullet character or picture.
- **Behavior:** The Define New Bullet dialog has Symbol (any character from a font), Picture (from a file only; online image search is not offered) and Font (font, style, size, color and effects of the bullet). It also sets bullet alignment (left, centered, right) and shows a preview.
- **UI location:** Home › Paragraph › Bullets drop-down › Define New Bullet.
- **Inputs/outputs:** Level definition.
- **Edge cases:** Bullets from symbol fonts need the font, otherwise a substitute glyph appears (XCT-FNT-002).
- **OOXML mapping:** `w:lvl` (`w:numFmt/@w:val="bullet"`, `w:lvlText/@w:val`, `w:rPr/w:rFonts`, `w:lvlJc`, `w:lvlPicBulletId`) and `w:numPicBullet` for picture bullets.
- **Tier:** V1
- **Depends on:** PAG-LST-001, PAG-TXT-004

### PAG-LST-005 — Define new number format
- **User task:** Number items as "Step 1:", "(a)" or "IV.".
- **Behavior:** The Define New Number Format dialog has:
  - Number style: 1, 2, 3; i, ii, iii; I, II, III; a, b, c; A, B, C; ordinals; and others.
  - Font for the number.
  - Number format: the editable template text around the number placeholder.
  - Alignment, and a preview.
- **UI location:** Home › Paragraph › Numbering drop-down › Define New Number Format.
- **Inputs/outputs:** Level definition.
- **Edge cases:** Deleting the number placeholder from the format turns the level into fixed text.
- **OOXML mapping:** `w:lvl` (`w:numFmt/@w:val` decimal | lowerRoman | upperRoman | lowerLetter | upperLetter | ordinal | …, `w:lvlText/@w:val` with `%1`…`%9` placeholders, `w:lvlJc`).
- **Tier:** V1
- **Depends on:** PAG-LST-001

### PAG-LST-006 — Multilevel lists
- **User task:** Create outlines such as 1, 1.1, 1.1.1.
- **Behavior:**
  - The Multilevel List gallery and Define New Multilevel List dialog work per level (1–9).
  - Per-level settings: number format text (including higher-level numbers), number style, start at, "Restart list after" a chosen level, Legal style numbering (Arabic numerals for all levels), alignment, "aligned at", "text indent at", "follow number with" (tab character, space, or nothing) with an optional tab stop, and "Set for All Levels".
  - The "More" section adds "Link level to style", the ListNum field list name, and "Apply changes to".
  - Change List Level moves an item to another level.
- **UI location:** Home › Paragraph › Multilevel List.
- **Inputs/outputs:** Abstract numbering definition.
- **Edge cases:** Levels without definitions inherit sensible defaults. A received list with more than nine levels is invalid and is clamped [product decision].
- **OOXML mapping:** `w:abstractNum` (`w:multiLevelType` singleLevel | multilevel | hybridMultilevel) › `w:lvl` (`@w:ilvl`, `w:start`, `w:lvlRestart`, `w:isLgl`, `w:suff` tab | space | nothing, `w:pPr/w:ind`, `w:pPr/w:tabs`).
- **Tier:** V1
- **Depends on:** PAG-LST-005

### PAG-LST-007 — List styles and heading numbering
- **User task:** Number headings automatically (Chapter 1, 1.1 …).
- **Behavior:** Linking each level of a multilevel list to a heading style (Heading 1 to level 1, and so on) numbers all headings consistently. List styles store a multilevel definition under a style name. Heading numbering feeds chapter numbers in captions and page numbers (PAG-LAY-011, PAG-REF).
- **UI location:** Define New Multilevel List › Link level to style; Multilevel List › Define New List Style.
- **Inputs/outputs:** Linked list and style definitions.
- **Edge cases:** Changing a linked heading style's indents changes the list level, and the reverse [UNVERIFIED].
- **OOXML mapping:** `w:lvl/w:pStyle`; `w:style[@w:type="numbering"]` with `w:pPr/w:numPr`; `w:abstractNum/w:styleLink`, `w:numStyleLink`; paragraph style `w:pPr/w:numPr`.
- **Tier:** V1
- **Depends on:** PAG-LST-006, PAG-STY-001

### PAG-LST-008 — List indents and number formatting
- **User task:** Adjust where numbers and text start, and format numbers separately from text.
- **Behavior:** Adjust List Indents (from the context menu) sets the number position, the text indent and "follow number with" (tab character, space or nothing). Increase and Decrease Indent change the level. The number's font, color and size can be set separately from the item text by selecting the numbers.
- **UI location:** Context menu › Adjust List Indents; Home › Paragraph › Increase/Decrease Indent; click a number to select them.
- **Inputs/outputs:** Level or paragraph indents; level run properties.
- **Edge cases:** A direct indent on a list paragraph overrides the level indent.
- **OOXML mapping:** `w:lvl/w:pPr/w:ind`, `w:lvl/w:suff`, `w:lvl/w:rPr`.
- **Tier:** MVP
- **Depends on:** PAG-LST-001, PAG-PAR-002

### PAG-LST-009 — Numbering in tables and LISTNUM fields
- **User task:** Number table cells, or number items inside a paragraph.
- **Behavior:** Selecting table cells and applying Numbering numbers each cell. LISTNUM fields insert in-paragraph numbers that follow a named multilevel list.
- **UI location:** Home › Numbering (in a table); Insert › Quick Parts › Field › ListNum.
- **Inputs/outputs:** Cell paragraphs with numbering; fields.
- **Edge cases:** none
- **OOXML mapping:** `w:numPr` in cell paragraphs; field `LISTNUM` (PAG-REF).
- **Tier:** V2
- **Depends on:** PAG-LST-006, PAG-TBL-001

## Sources
- https://support.microsoft.com/en-us/office/define-new-bullets-numbers-and-multilevel-lists-6c06ef65-27ad-4893-80c9-0b944cb81f5f
- https://support.microsoft.com/en-us/word/change-the-numbering-in-a-numbered-list
- https://support.microsoft.com/en-us/word/change-the-color-size-or-format-of-bullets-or-numbers-in-a-list-in-word
- https://support.microsoft.com/en-us/office/create-a-bulleted-or-numbered-list-a43daa30-1e9e-49ba-99f8-7177d1d750a4
- https://support.microsoft.com/en-us/word/create-custom-bullets-with-pictures-or-symbols
- https://support.microsoft.com/en-us/word/change-bullet-indents-in-word
- https://support.microsoft.com/en-us/office/number-your-headings-ce24e028-4cb4-4d4a-bf25-fb2c61fc6585
- https://support.microsoft.com/en-us/word/number-the-cells-in-a-table-in-word
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.numbering
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.abstractnum
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.numberinginstance
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.level
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.startnumberingvalue
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.numberingformat
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.leveltext
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.leveljustification
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.levelsuffixvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.islegalnumberingstyle
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.levelrestart
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.levelpicturebulletid
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.numberingpicturebullet
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.leveloverride
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.startoverridenumberingvalue
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.numberingproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.multileveltype
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.multilevelvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.stylelink
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.numberingstylelink
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.paragraphstyleidinlevel
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.numberformatvalues
