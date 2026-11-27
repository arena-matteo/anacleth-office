---
id: PAG-REF
title: Page references, fields, notes, links and mail merge
app: page
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/20_page/202_styles.md, kb/20_page/203_page-layout-sections.md, kb/20_page/206_lists.md, kb/20_page/208_review.md, kb/40_cross-cutting.md]
sources_count: 49
---

# Page references, fields, notes, links and mail merge

Many generated contents in Page are **fields**, including page numbers, tables of contents, captions, cross-references and indexes. A field is stored as an instruction (the field code) together with its last result. The product shows the stored result until the field is updated. Fields it cannot evaluate keep their stored result, which is always preserved. §"Field catalogue" lists every field named in the reference's official list (75 entries) with its tier.

**Planner note:**
- Field evaluation depends on layout (PAGE, NUMPAGES, PAGEREF) and on document state (SEQ, REF, STYLEREF). A TOC whose page numbers change the pagination needs a second pass.
- The product never contacts the network to update a field.
- Fields that run code or talk to other programs (MACROBUTTON, DATABASE, LINK, EMBED, PRINT) are never executed.

### PAG-REF-001 — Field model and field commands
- **User task:** Insert, update and inspect automatic content.
- **Behavior:**
  - Insert › Quick Parts › Field opens a dialog with categories, field names, field properties and options. Formatting switches can be added: `\*` for text format (including MERGEFORMAT, which keeps manual formatting on update), `\#` for number pictures and `\@` for date-time pictures.
  - Keys:
    - Ctrl+F9 inserts empty field braces.
    - F9 updates the selected fields; Ctrl+A then F9 updates all fields.
    - Shift+F9 toggles the selected field between code and result; Alt+F9 toggles all fields.
    - Ctrl+F11 locks a field and Ctrl+Shift+F11 unlocks it.
    - Ctrl+Shift+F9 unlinks a field, replacing it with its result.
    - F11 and Shift+F11 move to the next and previous field.
  - Settings: "update fields before printing", and field shading (never, always, when selected) [UNVERIFIED shading options].
- **UI location:** Insert › Text › Quick Parts › Field; context menu › Update Field, Edit Field, Toggle Field Codes.
- **Inputs/outputs:** Field code plus result.
- **Edge cases:**
  - A locked field never updates.
  - Fields the product cannot evaluate (see the catalogue) keep their result and show "cannot update" on F9.
  - Nested fields are evaluated inside-out.
- **OOXML mapping:** `w:fldSimple` (`@w:instr`, `@w:fldLock`, `@w:dirty`); complex fields: `w:r/w:fldChar[@w:fldCharType="begin"]`, `w:instrText`, `w:fldChar[@w:fldCharType="separate"]`, result runs, `w:fldChar[@w:fldCharType="end"]`; `w:settings/w:updateFields`.
- **Tier:** MVP
- **Depends on:** PAG-TXT-001

### PAG-REF-002 — Table of contents
- **User task:** Generate a table of contents from headings.
- **Behavior:**
  - References › Table of Contents offers automatic designs (the product's own) built from headings.
  - The Custom Table of Contents dialog sets: show page numbers, right-align page numbers, tab leader, formats ("From template" or presets), show levels (1–9), Options (build from styles with assigned levels, outline levels, and table entry fields), "use hyperlinks instead of page numbers" for the web view [UNVERIFIED label], and Modify for the TOC 1–9 styles.
  - Update Table offers "Update page numbers only" or "Update entire table". Right-click › Update Field does the same.
  - Missing entries usually mean the headings are not styled as headings.
- **UI location:** References › Table of Contents; Update Table.
- **Inputs/outputs:** A TOC field with a result containing hyperlinked entries and PAGEREF fields.
- **Edge cases:** A manually typed table is not updatable. Updating can change pagination, so update again if needed. The hidden `_Toc` bookmarks a TOC needs are created and preserved at MVP; the Bookmark dialog itself is V1 (PAG-REF-008).
- **OOXML mapping:** Field `TOC \o "1-3" \h \z \u` (switches as stored), often wrapped in `w:sdt` with a docPartObj gallery "Table of Contents" [UNVERIFIED gallery value]; entries use `TOC1`…`TOC9` paragraph styles and `PAGEREF _Toc… \h` fields with `w:bookmarkStart[@w:name="_Toc…"]` on headings.
- **Tier:** MVP
- **Depends on:** PAG-REF-001, PAG-STY-003

### PAG-REF-003 — Mark table of contents entries
- **User task:** Add non-heading text to the table of contents.
- **Behavior:** Alt+Shift+O opens Mark Table of Contents Entry (entry text, table identifier, level), which inserts a TC field. The TOC must be set to include table entry fields.
- **UI location:** Alt+Shift+O; References › Add Text (which instead sets an outline level) [UNVERIFIED distinction].
- **Inputs/outputs:** TC fields.
- **Edge cases:** TC fields are hidden text.
- **OOXML mapping:** Field `TC "text" \l n`.
- **Tier:** V2
- **Depends on:** PAG-REF-002

### PAG-REF-004 — Footnotes and endnotes
- **User task:** Add notes at the bottom of the page or the end of the document.
- **Behavior:**
  - Ctrl+Alt+F inserts a footnote and Ctrl+Alt+D an endnote (Mac Cmd+Option+F, Cmd+Option+E). This inserts a reference mark and moves the cursor to the note text. Alt+Shift+> and Alt+Shift+< go to the next and previous footnote.
  - The Footnote and Endnote dialog (References › Footnotes launcher) sets: location (footnotes at the bottom of the page or below the text; endnotes at the end of the section or the document), columns, number format, custom mark or symbol, start at, numbering (continuous, restart each section, restart each page), and apply changes to the whole document or this section.
  - Convert switches all footnotes to endnotes, all endnotes to footnotes, or swaps them.
  - The note area has a separator line and a continuation separator.
- **UI location:** References › Footnotes.
- **Inputs/outputs:** Note references and the note stories.
- **Edge cases:** Long footnotes continue on the next page with a continuation separator. Restarting per section needs a section break. Deleting the reference mark deletes the note.
- **OOXML mapping:** `w:footnoteReference`/`w:endnoteReference` (`@w:id`, `@w:customMarkFollows`) → `word/footnotes.xml` (`w:footnotes/w:footnote`) and `word/endnotes.xml` [UNVERIFIED part names]; `w:footnote/@w:type` normal | separator | continuationSeparator | continuationNotice; `w:footnotePr`/`w:endnotePr` (`w:pos` pageBottom | beneathText | sectEnd | docEnd, `w:numFmt`, `w:numStart`, `w:numRestart` continuous | eachSect | eachPage).
- **Tier:** MVP
- **Depends on:** PAG-LAY-001, PAG-TXT-001

### PAG-REF-005 — Captions
- **User task:** Number figures, tables and equations automatically.
- **Behavior:** Insert Caption opens a dialog with:
  - Label: Figure, Table, Equation, or a new label.
  - Position: above or below the selected item.
  - Exclude label from caption.
  - Numbering: format, include chapter number (chapter heading style and separator).
  - AutoCaption: add captions automatically when inserting chosen object types.

  The number is a SEQ field, and the paragraph uses the Caption style. Captions on floating objects should be grouped with the object or placed in a text box.
- **UI location:** References › Captions › Insert Caption.
- **Inputs/outputs:** Caption paragraph with a SEQ field.
- **Edge cases:** After objects are moved, update the fields to renumber. Chapter numbers require a unique, numbered heading style (PAG-LST-007).
- **OOXML mapping:** Field `SEQ Figure \* ARABIC` (plus `STYLEREF` for chapter numbers); `Caption` paragraph style.
- **Tier:** V1
- **Depends on:** PAG-REF-001, PAG-LST-007

### PAG-REF-006 — Table of figures
- **User task:** List all figures or tables with their pages.
- **Behavior:** Insert Table of Figures sets the caption label, show page numbers, right-align, tab leader, include label and number, and formats. Update Table offers "page numbers only" or the entire table.
- **UI location:** References › Captions › Insert Table of Figures; Update Table.
- **Inputs/outputs:** A TOC field with `\c "Label"`.
- **Edge cases:** Only captions created with the caption feature, or with the chosen style, are found.
- **OOXML mapping:** Field `TOC \h \z \c "Figure"`.
- **Tier:** V1
- **Depends on:** PAG-REF-005, PAG-REF-002

### PAG-REF-007 — Cross-references
- **User task:** Refer to "see Figure 2 on page 7" so that it stays correct.
- **Behavior:**
  - The Cross-reference dialog has:
    - Reference type: numbered item, heading, bookmark, footnote, endnote, equation, figure, table.
    - Insert reference to: for example the text, the page number, the number, "above/below", or the entire caption versus only the label and number.
    - "Insert as hyperlink".
    - "Include above/below", where available.
  - Targets are tracked with hidden bookmarks. Results update like fields.
- **UI location:** Insert › Links › Cross-reference; References › Captions › Cross-reference.
- **Inputs/outputs:** REF, PAGEREF or NOTEREF fields.
- **Edge cases:** Pressing Enter at the start of a referenced numbered item can move it outside the hidden bookmark. A deleted target produces an error result such as "Error! Reference source not found." [UNVERIFIED wording]. The product shows its own localized message.
- **OOXML mapping:** Fields `REF _Ref… \h`, `PAGEREF _Ref… \h`, `NOTEREF`; `w:bookmarkStart[@w:name="_Ref…"]`.
- **Tier:** V1
- **Depends on:** PAG-REF-008, PAG-REF-001

### PAG-REF-008 — Bookmarks
- **User task:** Mark a place to return to or refer to.
- **Behavior:** Insert › Bookmark: name (must start with a letter; letters, numbers and underscores; no spaces), Add, Delete, Go To, sort by name or location, show hidden bookmarks. Go To (Ctrl+G) can jump to a bookmark. Settings › Show bookmarks displays brackets around them.
- **UI location:** Insert › Links › Bookmark.
- **Inputs/outputs:** Named ranges.
- **Edge cases:** Hidden bookmarks start with an underscore and are created by the product (TOC, cross-references). Bookmarks can span table columns.
- **OOXML mapping:** `w:bookmarkStart` (`@w:id`, `@w:name`, `@w:colFirst`, `@w:colLast`), `w:bookmarkEnd` (`@w:id`).
- **Tier:** V1
- **Depends on:** PAG-TXT-001

### PAG-REF-009 — Hyperlinks
- **User task:** Link to web pages, files, places in the document or e-mail addresses.
- **Behavior:**
  - Ctrl+K opens Insert Hyperlink. Link to: Existing File or Web Page (address), Place in This Document (headings and bookmarks), Create New Document, or E-mail Address. A ScreenTip text can be set.
  - Typing a web address followed by Enter or Space converts it to a link automatically. This can be turned off (XCT-SPL-002).
  - Following a link hands the address to the operating system's default handler. The product itself does no network access.
- **UI location:** Insert › Links › Link; context menu › Edit Link, Open Link, Remove Hyperlink.
- **Inputs/outputs:** Hyperlink runs.
- **Edge cases:** Ctrl+click follows a link by default [UNVERIFIED default]. Links to deleted bookmarks do nothing and can be removed.
- **OOXML mapping:** `w:hyperlink` (`@r:id` → external relationship with TargetMode="External", `@w:anchor` for internal targets, `@w:tooltip`, `@w:history`); field `HYPERLINK` in older content.
- **Tier:** MVP
- **Depends on:** PAG-TXT-001, XCT-CLP-002

### PAG-REF-010 — Citations and bibliography
- **User task:** Cite sources and generate a bibliography in a citation style.
- **Behavior:**
  - Choose a style (for example APA or MLA). Insert Citation › Add New Source, or a placeholder.
  - The Source Manager lists the document's sources and a master list stored in the portable data folder (SHL-PRT-001).
  - Bibliography (or Works Cited) inserts a list that is updated with "Update Citations and Bibliography".
  - Citation styles are formatting rules written for the product. The reference's style files are not reused (see the open questions on style data and licensing).
- **UI location:** References › Citations & Bibliography.
- **Inputs/outputs:** Sources, CITATION and BIBLIOGRAPHY fields.
- **Edge cases:** Received documents keep their source list and cached field results even if the style is unknown.
- **OOXML mapping:** Sources stored in a custom XML part (`b:Sources` namespace) [UNVERIFIED part]; fields `CITATION tag \l lcid`, `BIBLIOGRAPHY`.
- **Tier:** V2
- **Depends on:** PAG-REF-001, SHL-PRT-001

### PAG-REF-011 — Index
- **User task:** Build a back-of-book index.
- **Behavior:**
  - Mark Entry (Alt+Shift+X) creates XE fields with a main entry, a subentry, and one of: cross-reference, current page, or page range (bookmark). Page numbers can be bold or italic. Mark All marks every occurrence.
  - Insert Index sets the type (indented or run-in), columns, language, right-aligned page numbers, tab leader and formats.
  - Update Index (or F9) rebuilds it.
- **UI location:** References › Index.
- **Inputs/outputs:** XE fields; INDEX field.
- **Edge cases:** XE fields are hidden text. Sorting follows the chosen language (XCT-LOC-001).
- **OOXML mapping:** Fields `XE "entry:subentry"`, `INDEX \e "…" \c "2"`.
- **Tier:** V2
- **Depends on:** PAG-REF-001

### PAG-REF-012 — Table of authorities
- **User task:** List legal citations by category.
- **Behavior:** Mark Citation (Alt+Shift+I) creates TA fields with a category. Insert Table of Authorities builds a TOA field per category. Update rebuilds it.
- **UI location:** References › Table of Authorities.
- **Inputs/outputs:** TA and TOA fields.
- **Edge cases:** none
- **OOXML mapping:** Fields `TA`, `TOA`.
- **Tier:** V2
- **Depends on:** PAG-REF-011

### PAG-REF-013 — Equation display
- **User task:** Read documents that contain math.
- **Behavior:** Office Math equations (inline or display) are laid out and rendered with fractions, scripts, radicals, matrices, n-ary operators and delimiters, using a math-capable font.
- **UI location:** Document canvas.
- **Inputs/outputs:** Rendered math.
- **Edge cases:** Without a math font, layout quality degrades; bundling a math font is a font-licensing question (XCT-FNT-003). Legacy EQ fields and embedded Equation Editor 3.0 objects show their stored images.
- **OOXML mapping:** `m:oMathPara`, `m:oMath` (Office MathML).
- **Tier:** V1
- **Depends on:** XCT-FNT-003, PAG-TXT-001

### PAG-REF-014 — Equation editor
- **User task:** Write equations.
- **Behavior:** Alt+= inserts an equation placeholder. Input can be typed in linear format, either UnicodeMath (for example `a/(b+c)`) or LaTeX (for example `\frac{a}{b+c}`). Ctrl+= converts to the built-up Professional format; converting back to linear uses Convert or a shortcut [UNVERIFIED shortcut: the localized pages give Ctrl+Shift+=]. An Equation tab offers structures and symbols. Math AutoCorrect replaces commands such as `\alpha` with symbols.
- **UI location:** Insert › Symbols › Equation; contextual Equation tab.
- **Inputs/outputs:** Office MathML.
- **Edge cases:** Ink equations are not supported (OUT).
- **OOXML mapping:** `m:oMath` content.
- **Tier:** V2
- **Depends on:** PAG-REF-013

### PAG-REF-015 — Content controls and legacy form fields
- **User task:** Fill in forms and templates.
- **Behavior:** Content controls in received documents can be filled in: plain text, rich text, check box, drop-down list, combo box and date picker. Placeholder text, title and locking ("cannot be deleted", "contents cannot be edited") are respected. Creating content controls (Developer tab) is V2. Legacy form fields are displayed and preserved.
- **UI location:** In the document; Developer › Controls (V2).
- **Inputs/outputs:** Structured document tags.
- **Edge cases:** Content controls bound to custom XML keep their binding and update the XML part [UNVERIFIED feasibility]. ActiveX controls are preserved and not run (OUT).
- **OOXML mapping:** `w:sdt` › `w:sdtPr` (`w:alias`, `w:tag`, `w:lock`, `w:placeholder`, `w:text`, `w:richText` [UNVERIFIED], `w14:checkbox`, `w:dropDownList`, `w:comboBox`, `w:date`, `w:dataBinding`) › `w:sdtContent`.
- **Tier:** V1
- **Depends on:** PAG-REF-001

### PAG-REF-016 — Mail merge
- **User task:** Produce personalized letters, envelopes or labels from a list.
- **Behavior:**
  - Mailings › Start Mail Merge sets the document type: letters, e-mails (OUT), envelopes, labels or directory.
  - Select Recipients accepts a Grid workbook, CSV or a new list. Outlook contacts are OUT.
  - Insert Merge Field adds fields, along with Address Block, Greeting Line and Rules (IF, Next Record, Skip Record If, Fill-in, Ask, Set Bookmark, Merge Record #, Merge Sequence #).
  - Preview Results.
  - Finish & Merge produces a new document or prints. Sending e-mail is OUT.
- **UI location:** Mailings tab.
- **Inputs/outputs:** Main document plus local data source → merged document.
- **Edge cases:** Data source paths are stored and may not exist on another machine. The product asks for the source again.
- **OOXML mapping:** `w:settings/w:mailMerge` [UNVERIFIED]; fields `MERGEFIELD`, `ADDRESSBLOCK`, `GREETINGLINE`, `NEXT`, `NEXTIF`, `SKIPIF`, `MERGEREC`, `MERGESEQ`.
- **Tier:** V2
- **Depends on:** PAG-REF-001, GRD-IO-001

## Field catalogue

Every field in the reference's official field-code list. "Purpose" is a one-line summary in our own words, taken from each field's reference page (all 75 pages fetched). The tier is when the product can **update** the field. Before that tier, the stored result is shown and preserved. OUT means the field is never evaluated.

| Field | Purpose | Tier | Feature |
|---|---|---|---|
| AddressBlock | Mail-merge address block | V2 | PAG-REF-016 |
| Advance | Shifts the position of following text | V2 | PAG-REF-001 |
| Ask | Prompts for a value and stores it in a bookmark | V2 | PAG-REF-016 |
| Author | Author name from document properties | V1 | PAG-REF-001 |
| AutoNum | Sequential paragraph number (not manually updatable) | V2 | PAG-LST-009 |
| AutoNumLgl | Legal-style paragraph number | V2 | PAG-LST-009 |
| AutoNumOut | Outline-style paragraph number (obsolete) | V2 | PAG-LST-009 |
| AutoText | Inserts an AutoText entry | V2 | PAG-REF-001 |
| AutoTextList | Menu of AutoText entries from the template | OUT (needs template AutoText infrastructure; result preserved) | PAG-REF-001 |
| Bibliography | List of cited sources in the chosen style | V2 | PAG-REF-010 |
| Citation | In-text citation in the chosen style | V2 | PAG-REF-010 |
| Comments | The Comments document property | V1 | PAG-REF-001 |
| Compare | Compares two values, giving 1 or 0 | V2 | PAG-REF-016 |
| CreateDate | Date and time the document was first saved under its name | V1 | PAG-REF-001 |
| Database | Results of a database query as a table | OUT (external database connectivity) | PAG-REF-001 |
| Date | Current date, formatted | MVP | PAG-REF-001 |
| DocProperty | A named document property | V1 | PAG-REF-001 |
| DocVariable | Value of a document variable | V2 | PAG-REF-001 |
| Embed | Embedded OLE object from another program | OUT (OLE hosting; stored picture shown) | PAG-REF-001 |
| Eq | Legacy equation | V2 | PAG-REF-013 |
| FileName | File name of the document | V1 | PAG-REF-001 |
| FileSize | Document size in bytes | V1 | PAG-REF-001 |
| Fill-In | Prompts for text and shows the answer | V2 | PAG-REF-016 |
| = (Formula) | Calculates a number from an expression | V2 | PAG-TBL-012 |
| GoToButton | Jump command activated by double-click | V2 | PAG-REF-008 |
| GreetingLine | Mail-merge greeting line | V2 | PAG-REF-016 |
| Hyperlink | Link to another location or file | MVP | PAG-REF-009 |
| If | Conditional text from a comparison | V2 | PAG-REF-016 |
| IncludePicture | Picture from a named file | V2 (local files only) | PAG-IMG-001 |
| IncludeText | Text from another document or part of it | V2 (local files only) | PAG-REF-001 |
| Index | Builds the index from XE entries | V2 | PAG-REF-011 |
| Info | A document information item | V1 | PAG-REF-001 |
| Keywords | The Keywords document property | V1 | PAG-REF-001 |
| LastSavedBy | Name of the last person who saved | V1 | PAG-REF-001 |
| Link | OLE link to data in another program | OUT (OLE automation; cached result shown) | PAG-REF-001 |
| ListNum | Number anywhere within a paragraph | V2 | PAG-LST-009 |
| MacroButton | Runs a macro on double-click | OUT (macros are never run) | PAG-REF-001 |
| MergeField | Merge-field placeholder | V2 | PAG-REF-016 |
| MergeRec | Ordinal of the current merge record | V2 | PAG-REF-016 |
| MergeSeq | Count of merged records | V2 | PAG-REF-016 |
| Next | Moves to the next merge record in the same document | V2 | PAG-REF-016 |
| NextIf | Conditionally moves to the next merge record | V2 | PAG-REF-016 |
| NoteRef | Reference mark of a bookmarked footnote or endnote | V1 | PAG-REF-007 |
| NumChars | Character count of the document | V1 | PAG-REF-001 |
| NumPages | Total page count | MVP | PAG-LAY-011 |
| NumWords | Word count of the document | V1 | PAG-REF-001 |
| Page | Current page number | MVP | PAG-LAY-011 |
| PageRef | Page number of a bookmark | MVP | PAG-REF-002 |
| Print | Sends control codes to the printer | OUT (printer-specific codes) | PAG-REF-001 |
| PrintDate | Date and time last printed | V1 | PAG-REF-001 |
| Private | Data kept from converted file formats | OUT (no displayed result; preserved) | PAG-REF-001 |
| Quote | Literal text | V2 | PAG-REF-001 |
| RD (Referenced Document) | Includes another file in TOC/TOA/index building | V2 (local files only) | PAG-REF-002 |
| Ref | Content of a bookmark | V1 | PAG-REF-007 |
| RevNum | Revision count from properties | V1 | PAG-REF-001 |
| SaveDate | Date and time last saved | V1 | PAG-REF-001 |
| Section | Current section number | V1 | PAG-LAY-001 |
| SectionPages | Page count of the current section | MVP | PAG-LAY-011 |
| Seq (Sequence) | Sequential number for a named series | V1 | PAG-REF-005 |
| Set | Assigns a value to a bookmark | V2 | PAG-REF-016 |
| SkipIf | Conditionally skips the current merge document | V2 | PAG-REF-016 |
| StyleRef | Text of the nearest paragraph with a given style | V1 | PAG-REF-005 |
| Subject | The Subject document property | V1 | PAG-REF-001 |
| Symbol | A character by code | V1 | PAG-TXT-004 |
| TA (Table of Authorities Entry) | Marks a table-of-authorities entry | V2 | PAG-REF-012 |
| TC (Table of Contents Entry) | Marks a table-of-contents entry | V2 | PAG-REF-003 |
| Template | File name of the attached template | V1 | PAG-STY-013 |
| Time | Current time, formatted | MVP | PAG-REF-001 |
| Title | The Title document property | V1 | PAG-REF-001 |
| TOA (Table of Authorities) | Builds a table of authorities | V2 | PAG-REF-012 |
| TOC (Table of Contents) | Builds a table of contents | MVP | PAG-REF-002 |
| UserAddress | User mailing address from settings | V2 | PAG-REF-001 |
| UserInitials | User initials from settings | V1 | PAG-REF-001 |
| UserName | User name from settings | V1 | PAG-REF-001 |
| XE (Index Entry) | Marks an index entry | V2 | PAG-REF-011 |

## Sources
- https://support.microsoft.com/en-us/word/list-of-field-codes-in-word
- https://support.microsoft.com/en-us/word/format-field-results
- https://support.microsoft.com/en-us/word/update-fields
- https://support.microsoft.com/en-us/word/format-or-customize-a-table-of-contents-in-word
- https://support.microsoft.com/en-us/office/update-a-table-of-contents-6c727329-d8fd-44fe-83b7-fa7fe3d8ac7a
- https://support.microsoft.com/en-us/word/training/insert-a-table-of-contents
- https://support.microsoft.com/en-us/word/add-footnotes-and-endnotes
- https://support.microsoft.com/en-us/accessibility/word/use-a-screen-reader-to-read-and-edit-footnotes-and-endnotes-in-word
- https://support.microsoft.com/en-us/word/add-format-or-delete-captions-in-word
- https://support.microsoft.com/en-us/word/add-chapter-numbers-to-captions-in-word
- https://support.microsoft.com/en-us/word/insert-a-table-of-figures
- https://support.microsoft.com/en-us/word/create-a-cross-reference
- https://support.microsoft.com/en-us/word/add-or-delete-bookmarks-in-a-word-document-or-outlook-message
- https://support.microsoft.com/en-us/word/create-or-edit-a-hyperlink
- https://support.microsoft.com/en-us/office/add-hyperlinks-to-a-location-within-the-same-document-1f24fc4f-7ccd-4c5f-87e1-9ddefb672e0e
- https://support.microsoft.com/en-us/word/add-or-change-sources-citations-and-bibliographies
- https://support.microsoft.com/en-us/office/create-and-update-an-index-cc502c71-a605-41fd-9a02-cda9d14bf073
- https://support.microsoft.com/en-us/word/create-a-table-of-authorities
- https://support.microsoft.com/en-us/word/linear-format-equations-using-unicodemath-and-latex-in-word
- https://support.microsoft.com/en-us/accessibility/word/keyboard-shortcuts-in-word
- https://support.microsoft.com/en-us/word/field-codes-addressblock-field
- https://support.microsoft.com/en-us/word/field-codes-ask-field
- https://support.microsoft.com/en-us/word/field-codes-database-field
- https://support.microsoft.com/en-us/word/field-codes-embed-field
- https://support.microsoft.com/en-us/word/field-codes-link-field
- https://support.microsoft.com/en-us/word/field-codes-macrobutton-field
- https://support.microsoft.com/en-us/word/field-codes-print-field
- https://support.microsoft.com/en-us/word/field-codes-private-field
- https://support.microsoft.com/en-us/word/field-codes-seq-sequence-field
- https://support.microsoft.com/en-us/word/field-codes-toc-table-of-contents-field
- https://support.microsoft.com/en-us/word/field-codes-xe-index-entry-field
- https://support.microsoft.com/en-us/word/field-codes-rd-referenced-document-field
- https://support.microsoft.com/en-us/word/field-codes-autotextlist-field
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.simplefield
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.fieldchar
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.fieldcharvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.fieldcode
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.footnotereference
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.footnote
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.footnoteendnotevalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.footnoteproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.footnotepositionvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.endnotepositionvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.restartnumbervalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.bookmarkstart
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.hyperlink
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.sdtblock
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.math.officemath
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.updatefieldsonopen
