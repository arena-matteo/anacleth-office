---
id: PAG-LAY
title: Page page layout, sections, headers and footers
app: page
tiers_present: [MVP, V1, V2]
related_files: [kb/20_page/201_text-and-paragraph.md, kb/20_page/207_references.md, kb/20_page/200_ui-layout.md, kb/40_cross-cutting.md, kb/20_page/210_file-io.md]
sources_count: 34
---

# Page page layout, sections, headers and footers

A document is divided into one or more sections. Each section carries its own page geometry, columns, headers and footers, page numbering, line numbering and page borders. The last section's properties are stored at the end of the body; the properties of every earlier section are stored at its section break. Printing and PDF export of the laid-out pages are shared features (XCT-PRN-001, XCT-PDF-001).

**Planner note:** pagination depends on the text layout engine (see `201_text-and-paragraph.md`). Headers, footers and page-number fields are laid out per page after body pagination. A change in page count can change field results such as NUMPAGES, so the layout may need to iterate until it is stable.

## Sections and breaks

### PAG-LAY-001 — Section breaks
- **User task:** Change layout (orientation, columns, headers, numbering) for part of a document.
- **Behavior:** Layout › Breaks offers four section breaks:
  - Next Page: the new section starts on the following page.
  - Continuous: the new section starts on the same page, typically to change the number of columns.
  - Even Page: the new section starts on the next even-numbered page, inserting a blank page if needed.
  - Odd Page: the new section starts on the next odd-numbered page, inserting a blank page if needed.

  A break is shown as a labelled double line when formatting marks are visible (PAG-TXT-003). Deleting a break merges the two sections; the merged section takes the properties of the section that followed the break [UNVERIFIED].
- **UI location:** Layout › Page Setup › Breaks.
- **Inputs/outputs:** Section boundaries.
- **Edge cases:** Next Page, Even Page and Odd Page breaks can produce blank-looking pages. Files may also contain a "next column" section type, which is preserved.
- **OOXML mapping:** `w:pPr/w:sectPr` on the last paragraph of each section and `w:body/w:sectPr` for the final section; `w:sectPr/w:type` (`@w:val` nextPage | continuous | evenPage | oddPage | nextColumn).
- **Tier:** MVP
- **Depends on:** PAG-TXT-001

### PAG-LAY-002 — Page and column breaks
- **User task:** Force text onto the next page or column.
- **Behavior:** A page break (Ctrl+Enter; Insert › Page Break; Layout › Breaks › Page) ends the current page. A column break (Ctrl+Shift+Enter; Layout › Breaks › Column) moves the following text to the top of the next column. A text-wrapping break ends the line and moves the following text below any wrapped object [UNVERIFIED label].
- **UI location:** Insert › Pages › Page Break; Layout › Breaks.
- **Inputs/outputs:** Break characters in runs.
- **Edge cases:** A column break in a single-column section acts like a page break [UNVERIFIED].
- **OOXML mapping:** `w:r/w:br` (`@w:type` page | column | textWrapping, `@w:clear`).
- **Tier:** MVP
- **Depends on:** PAG-TXT-001

## Page geometry

### PAG-LAY-003 — Margins and gutter
- **User task:** Set the white space around the text.
- **Behavior:** Margins can be chosen from a preset list of the product's own presets, or set in Custom Margins: top, bottom, left, right, gutter and gutter position (left or top). The gutter adds space on the binding side. Changes apply to the whole document, to this section, or from this point forward.
- **UI location:** Layout › Page Setup › Margins; Page Setup dialog › Margins tab.
- **Inputs/outputs:** Section margins.
- **Edge cases:** The gutter position is fixed automatically when mirror margins, 2 pages per sheet or book fold is active (PAG-LAY-004). Margins smaller than the printer's printable area trigger a warning when printing [UNVERIFIED].
- **OOXML mapping:** `w:sectPr/w:pgMar` (`@w:top`, `@w:right`, `@w:bottom`, `@w:left`, `@w:header`, `@w:footer`, `@w:gutter`); `w:settings/w:gutterAtTop`.
- **Tier:** MVP
- **Depends on:** PAG-LAY-001

### PAG-LAY-004 — Multiple-page setups: mirror margins, 2 pages per sheet, book fold
- **User task:** Lay out documents for double-sided or booklet printing.
- **Behavior:**
  - Mirror margins: Left and Right become Inside and Outside, mirrored on facing pages.
  - 2 pages per sheet: two logical pages are printed on one sheet.
  - Book fold: switches to landscape and prints pages in booklet order. "Sheets per booklet" splits a long document into several booklets.
  - Printing booklets needs double-sided printing, automatic or manual (XCT-PRN-001).
- **UI location:** Page Setup › Margins › Multiple pages.
- **Inputs/outputs:** Document settings.
- **Edge cases:** Book fold imposition must be handled by the product's print and PDF pipeline, not the printer driver [product decision].
- **OOXML mapping:** `w:settings/w:mirrorMargins`, `w:printTwoOnOne`, `w:bookFoldPrinting`, `w:bookFoldPrintingSheets` [UNVERIFIED last name].
- **Tier:** V1
- **Depends on:** PAG-LAY-003, XCT-PRN-001

### PAG-LAY-005 — Orientation
- **User task:** Turn pages to landscape for wide content.
- **Behavior:** Layout › Orientation switches between portrait and landscape. In Page Setup, the choice applies to the whole document, this section, this point forward (inserting a section break), or the selected text (inserting section breaks around it).
- **UI location:** Layout › Page Setup › Orientation; Page Setup dialog.
- **Inputs/outputs:** Section page size and orientation.
- **Edge cases:** Mixing orientations requires sections. Headers on landscape pages keep running along the long edge [UNVERIFIED].
- **OOXML mapping:** `w:pgSz` (`@w:w`, `@w:h`, `@w:orient` portrait | landscape).
- **Tier:** MVP
- **Depends on:** PAG-LAY-001

### PAG-LAY-006 — Paper size
- **User task:** Match the page to the paper (A4, Letter, Legal, envelopes).
- **Behavior:** Layout › Size lists common sizes. More Paper Sizes opens the Paper tab, with custom width and height and paper source (tray) per first page and other pages. The default size follows the locale (A4 or Letter) [product decision; see open questions].
- **UI location:** Layout › Page Setup › Size; Page Setup › Paper tab.
- **Inputs/outputs:** Section page size.
- **Edge cases:** Printing to a printer without the size scales or crops the output depending on driver settings (XCT-PRN-002).
- **OOXML mapping:** `w:pgSz` (`@w:w`, `@w:h`, `@w:code` paper code); `w:paperSrc` [UNVERIFIED].
- **Tier:** MVP
- **Depends on:** PAG-LAY-001

### PAG-LAY-007 — Vertical alignment of text on the page
- **User task:** Center a cover page vertically.
- **Behavior:** Page Setup › Layout › Vertical alignment: Top, Center, Justified or Bottom, applied to the section or to the selected text.
- **UI location:** Page Setup dialog › Layout tab.
- **Inputs/outputs:** Section property.
- **Edge cases:** It only takes effect on pages that are not full.
- **OOXML mapping:** `w:sectPr/w:vAlign` (`@w:val` top | center | both | bottom).
- **Tier:** V1
- **Depends on:** PAG-LAY-008

### PAG-LAY-008 — Page Setup dialog
- **User task:** Set all page properties together.
- **Behavior:** The dialog has three tabs:
  - Margins: margins, gutter, orientation, multiple pages, preview, Apply to.
  - Paper: size and paper source.
  - Layout: section start type, headers and footers options (different odd and even, different first page, distance from edge), vertical alignment, line numbers, borders.

  The dialog also has Set As Default [UNVERIFIED label].
- **UI location:** Layout › Page Setup › dialog launcher.
- **Inputs/outputs:** Section properties.
- **Edge cases:** Opening the dialog on a selection spanning several sections shows mixed values as blank.
- **OOXML mapping:** As PAG-LAY-001…007.
- **Tier:** MVP
- **Depends on:** PAG-LAY-003, PAG-LAY-005, PAG-LAY-006

### PAG-LAY-009 — Text columns
- **User task:** Lay out text in newspaper-style columns.
- **Behavior:** Layout › Columns provides presets (one to three columns, plus left- or right-weighted layouts) and More Columns. The dialog sets the number of columns, the width and spacing of each column, "Equal column width", "Line between" and Apply to. Text flows to the bottom of one column, then to the top of the next.
- **UI location:** Layout › Page Setup › Columns.
- **Inputs/outputs:** Section column definitions.
- **Edge cases:** Balancing columns at the end of a section requires a continuous section break [UNVERIFIED reference behavior].
- **OOXML mapping:** `w:sectPr/w:cols` (`@w:num`, `@w:space`, `@w:equalWidth`, `@w:sep`) › `w:col` (`@w:w`, `@w:space`).
- **Tier:** V1
- **Depends on:** PAG-LAY-001

## Headers, footers and numbering

### PAG-LAY-010 — Headers and footers
- **User task:** Repeat titles, dates or page numbers at the top or bottom of every page.
- **Behavior:**
  - Double-click the top or bottom margin, or use Insert › Header or Footer, to edit the header or footer. The body text is dimmed while editing. Close Header and Footer, or Esc, returns to the body.
  - The contextual Header & Footer tab offers:
    - Different First Page.
    - Different Odd & Even Pages (a document-wide setting).
    - Link to Previous, per section and per header or footer type. Sections are linked by default.
    - Header from Top and Footer from Bottom distances [UNVERIFIED labels; the distances exist in the file format].
    - Previous and Next navigation.
  - Alt+Shift+R copies the header or footer used in the previous section.
  - Galleries of header and footer designs contain the product's own designs (IP hygiene).
- **UI location:** Insert › Header & Footer; contextual Header & Footer tab.
- **Inputs/outputs:** Header and footer parts per section and type (default, first, even).
- **Edge cases:**
  - Unlinking a section copies the previous content so that it can be edited separately.
  - Turning on Different First Page with an empty first-page header removes the header from the first page.
  - Headers may contain tables, images and fields.
- **OOXML mapping:** `w:sectPr/w:headerReference` and `w:footerReference` (`@w:type` default | first | even, `@r:id`) → `word/headerN.xml` (`w:hdr`), `word/footerN.xml` (`w:ftr`); `w:sectPr/w:titlePg`; `w:settings/w:evenAndOddHeaders`; distances in `w:pgMar/@w:header`, `@w:footer`.
- **Tier:** MVP
- **Depends on:** PAG-LAY-001, PAG-TXT-001

### PAG-LAY-011 — Page numbers
- **User task:** Number pages, including different numbering per section.
- **Behavior:**
  - Insert › Page Number places a PAGE field at the top or bottom of the page, in the page margins, or at the current position, using the product's own designs.
  - "Page X of Y" adds a NUMPAGES field (total pages) or a SECTIONPAGES field (pages in the section).
  - Format Page Numbers sets:
    - Number format (1, 2, 3; a, b, c; A, B, C; i, ii, iii; I, II, III; and others).
    - Include chapter number: chapter heading style and separator.
    - Page numbering: continue from the previous section, or start at a given number.
  - Typical use: front matter in lowercase Roman numerals, then the body restarting at 1.
- **UI location:** Insert › Header & Footer › Page Number; Header & Footer tab.
- **Inputs/outputs:** Section numbering properties; fields.
- **Edge cases:** "Start at 0" lets an unnumbered cover page be followed by page 1. Field results update during layout (Planner note).
- **OOXML mapping:** `w:sectPr/w:pgNumType` (`@w:fmt` decimal | lowerRoman | upperRoman | lowerLetter | upperLetter | numberInDash | …, `@w:start`, `@w:chapStyle`, `@w:chapSep`); fields `PAGE`, `NUMPAGES`, `SECTIONPAGES` as `w:fldSimple` or `w:fldChar`/`w:instrText` (PAG-REF).
- **Tier:** MVP
- **Depends on:** PAG-LAY-010

### PAG-LAY-012 — Line numbers
- **User task:** Number lines for legal or review documents.
- **Behavior:** Layout › Line Numbers offers None, Continuous, Restart Each Page, Restart Each Section and Suppress for Current Paragraph. Line Numbering Options sets: start at, distance from text, count by (interval), and restart rule. Lines in tables, footnotes, endnotes, text boxes, headers and footers are not numbered.
- **UI location:** Layout › Page Setup › Line Numbers; Page Setup › Layout › Line Numbers.
- **Inputs/outputs:** Section property; paragraph suppression flag.
- **Edge cases:** Numbers above 999 may be cut off with narrow margins in the reference; the product should avoid clipping.
- **OOXML mapping:** `w:sectPr/w:lnNumType` (`@w:countBy`, `@w:start`, `@w:distance`, `@w:restart` continuous | newPage | newSection); `w:pPr/w:suppressLineNumbers`.
- **Tier:** V2
- **Depends on:** PAG-LAY-008

## Page decoration

### PAG-LAY-013 — Page borders
- **User task:** Frame pages with a border.
- **Behavior:** Design › Page Borders opens the Page Border tab of Borders and Shading: setting (none, box, shadow, 3-D, custom), line style, color, width, art borders, and Apply to (whole document, this section, first page only, all except first page). Options sets the margin and whether it is measured from the edge of the page or from the text.
- **UI location:** Design › Page Background › Page Borders.
- **Inputs/outputs:** Section page borders.
- **Edge cases:** Art borders depend on built-in border artwork, which must be original (IP hygiene). Art borders in received files are preserved and drawn as a plain line when the artwork is not available [product decision].
- **OOXML mapping:** `w:sectPr/w:pgBorders` (`@w:offsetFrom` page | text, `@w:display`, `@w:zOrder`; `w:top`, `w:left`, `w:bottom`, `w:right` with `@w:val`, `@w:sz`, `@w:space`, `@w:color`, `@w:art`).
- **Tier:** V1
- **Depends on:** PAG-LAY-001, PAG-PAR-007

### PAG-LAY-014 — Page color and background
- **User task:** Give pages a colored or patterned background.
- **Behavior:** Design › Page Color offers theme and standard colors, More Colors and No Color. Fill Effects provides gradient, texture, pattern and picture fills; patterns and textures are tiled. By default the background is displayed but not printed, and a print option turns printing on [UNVERIFIED default].
- **UI location:** Design › Page Background › Page Color.
- **Inputs/outputs:** Document background.
- **Edge cases:** Texture artwork must be original (IP hygiene).
- **OOXML mapping:** `w:document/w:background` (`@w:color`, `@w:themeColor`; VML fill for effects [UNVERIFIED]); `w:settings/w:displayBackgroundShape`.
- **Tier:** V2
- **Depends on:** PAG-LAY-008

### PAG-LAY-015 — Watermarks
- **User task:** Mark pages as DRAFT or CONFIDENTIAL, or add a faint logo.
- **Behavior:** Design › Watermark offers the product's preset text watermarks, Custom Watermark (picture with scale and washout, or text with language, font, size, color, semitransparency, diagonal or horizontal layout) and Remove Watermark. A watermark is placed in the header so that it repeats on every page of the section. "Insert at Current Document Position" puts one on a single page as a text box.
- **UI location:** Design › Page Background › Watermark.
- **Inputs/outputs:** Shape anchored in the header.
- **Edge cases:** Received watermarks are shapes in the header and are preserved even when they are not recognized as watermarks.
- **OOXML mapping:** A shape in `w:hdr` (VML `v:shape` with `v:textpath`, or DrawingML) [UNVERIFIED exact markup].
- **Tier:** V1
- **Depends on:** PAG-LAY-010, PAG-IMG-001

## Sources
- https://support.microsoft.com/en-us/word/insert-a-section-break
- https://support.microsoft.com/en-us/word/use-section-breaks-to-change-the-layout-or-formatting-in-one-section-of-your-word-document
- https://support.microsoft.com/en-us/word/insert-a-page-break-in-word
- https://support.microsoft.com/en-us/word/remove-blank-page-section-break
- https://support.microsoft.com/en-us/word/insert-a-column-break
- https://support.microsoft.com/en-us/office/set-gutter-margins-3f70f182-7420-4936-9efc-72dc5efd0b78
- https://support.microsoft.com/en-us/word/set-mirror-margins-for-facing-pages
- https://support.microsoft.com/en-us/office/create-a-booklet-or-book-in-word-dfd94694-fa4f-4c71-a1c7-737c31539e4a
- https://support.microsoft.com/en-us/word/training/change-page-orientation-to-landscape-or-portrait
- https://support.microsoft.com/en-us/word/align-text-left-or-right-center-text-or-justify-text-on-a-page
- https://support.microsoft.com/en-us/office/adjust-column-widths-on-a-page-297168f9-4ea0-46e0-afad-6fdacd6b3edc
- https://support.microsoft.com/en-us/office/insert-a-line-between-columns-on-a-page-c818ee1f-92c3-43b6-aecd-1227964530d5
- https://support.microsoft.com/en-us/office/link-to-previous-7b3bb5d6-d7e5-44fe-b2f1-ec71f8d9f193
- https://support.microsoft.com/en-us/office/create-different-headers-or-footers-for-odd-and-even-pages-c1b99d1a-38b1-40ff-8338-4897b89be2ef
- https://support.microsoft.com/en-us/word/change-or-delete-a-header-or-footer-on-a-single-page
- https://support.microsoft.com/en-us/word/customize-page-numbers-and-their-formats-in-different-word-document-sections
- https://support.microsoft.com/en-us/word/start-page-numbering-later-in-your-document
- https://support.microsoft.com/en-us/word/include-total-number-of-pages-in-the-page-number-in-word
- https://support.microsoft.com/en-us/office/add-or-remove-line-numbers-b67cd35e-422c-42eb-adc9-256ca9802e22
- https://support.microsoft.com/en-au/office/add-a-border-to-a-page-82c2078a-af86-4f5a-ae2a-517164ba5801
- https://support.microsoft.com/en-us/word/add-change-or-delete-the-background-color-in-word
- https://support.microsoft.com/en-us/word/insert-a-watermark-on-just-one-page
- https://support.microsoft.com/en-us/accessibility/word/keyboard-shortcuts-in-word
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.sectionproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.sectionmarkvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.pagemargin
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.pagesize
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.columns
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.pagenumbertype
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.numberformatvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.headerfootervalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.linenumberrestartvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.pageborders
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.verticaljustificationvalues
