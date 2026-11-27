---
id: PAG-IO
title: Page file input/output
app: page
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/10_grid/18_file-io.md, kb/40_cross-cutting.md, kb/02_launcher-and-shell.md, kb/20_page/208_review.md, kb/90_handoff/open-questions.md]
sources_count: 23
---

# Page file input/output

Native format: OOXML WordprocessingML (`.docx`). Secondary formats: OpenDocument Text (`.odt`), Rich Text Format (`.rtf`) and plain text (`.txt`). PDF is export only (XCT-PDF-001). The preservation rule is the same as in Grid (GRD-IO-003): content that is not understood is kept and written back.

**Planner note:**
- A `.docx` package is found by following relationships from the main document part. Part file names such as `word/document.xml` are conventional, not mandatory, so readers must resolve parts by relationship type.
- Important parts: Main Document (`w:document`), Style Definitions (`w:styles`), Numbering Definitions (`w:numbering`), Document Settings (`w:settings`), Font Table, Theme, Header (`w:hdr`), Footer (`w:ftr`), Footnotes (`w:footnotes`), Endnotes (`w:endnotes`), Comments (`w:comments`), Glossary Document (`w:glossaryDocument`), media and custom XML.
- Word-specific extensions are documented in [MS-DOCX].

### PAG-IO-001 — Open .docx documents
- **User task:** Open documents received from others.
- **Behavior:**
  - Reads the package and every part listed above into the document model: sections, paragraphs, runs, tables, fields, notes, comments, revisions, objects and properties.
  - Both transitional and strict conformance are accepted [UNVERIFIED prevalence of strict].
  - Unknown parts, elements and attributes are retained (PAG-IO-003).
  - The compatibility mode stored in the settings is read and honored by layout (PAG-IO-004).
- **UI location:** File › Open (SHL-LCH-003).
- **Inputs/outputs:** `.docx` → document.
- **Edge cases:**
  - Very long documents are laid out progressively, and the first pages appear before the rest is paginated [product decision].
  - Malformed packages trigger repair (PAG-IO-013).
  - Embedded fonts are used for display if their licence flags allow it (XCT-FNT-004).
- **OOXML mapping:** `[Content_Types].xml`, `_rels/.rels` → main document part (`w:document/w:body`) and its relationships; `docProps/core.xml`, `docProps/app.xml`.
- **Tier:** MVP
- **Depends on:** SHL-LCH-003, PAG-TXT-001

### PAG-IO-002 — Save .docx documents
- **User task:** Save work in the standard format.
- **Behavior:**
  - Writes a valid transitional package: document, styles, numbering, settings, font table, theme, headers and footers, notes, comments with their extension parts, media, and properties.
  - Stored field results are written as they are; rsid attributes may be dropped [product decision].
  - Saving uses safe save (XCT-ASV-005) and updates the statistics in the document properties.
- **UI location:** File › Save (Ctrl+S), Save As (F12).
- **Inputs/outputs:** Document → `.docx`.
- **Edge cases:** A document opened from a non-native format saves to `.docx` only through Save As, with a format question [UNVERIFIED reference flow].
- **OOXML mapping:** As PAG-IO-001.
- **Tier:** MVP
- **Depends on:** PAG-IO-001, XCT-ASV-005

### PAG-IO-003 — Preservation of unsupported content
- **User task:** Edit a sophisticated document without losing features the product lacks.
- **Behavior:**
  - Kept unchanged: SmartArt, ActiveX, OLE objects, ink, custom XML, glossary documents, unknown `mc:AlternateContent` choices, unknown extension elements, and unsupported fields with their results.
  - The info bar lists what is preserved but not editable.
  - Edits next to preserved content keep that content in place. If the user deletes the paragraph that contains preserved content, the content is deleted with it.
- **UI location:** Info bar on open.
- **Inputs/outputs:** Opaque parts and elements.
- **Edge cases:** Digital signatures become invalid after any save, and the user is warned.
- **OOXML mapping:** Any part; `mc:Ignorable`, `mc:AlternateContent` (ECMA-376 Part 3).
- **Tier:** MVP
- **Depends on:** PAG-IO-001, GRD-IO-003

### PAG-IO-004 — Compatibility mode
- **User task:** Keep the layout of documents made with older versions.
- **Behavior:**
  - Documents from earlier versions open in Compatibility Mode, shown in the title bar with the version.
  - Layout follows that mode's rules, as far as the product implements them.
  - Convert upgrades the document to the current mode, which may change the layout, after confirmation.
- **UI location:** Title bar indicator; File › Info › Convert.
- **Inputs/outputs:** Compatibility settings.
- **Edge cases:** Individual compatibility options that the product does not implement are preserved and listed in the open questions [OOXML fidelity target].
- **OOXML mapping:** `w:settings/w:compat` › `w:compatSetting` (`@w:name` such as compatibilityMode, `@w:uri`, `@w:val`) and legacy compatibility flags.
- **Tier:** V1
- **Depends on:** PAG-IO-001

### PAG-IO-005 — Macro-enabled documents (.docm, .dotm)
- **User task:** Open a document that contains macros.
- **Behavior:** The document opens and macros never run. An info bar explains that macros are disabled. Saving as `.docm` keeps the VBA part byte for byte; saving as `.docx` drops it after a warning.
- **UI location:** Info bar; Save As type list.
- **Inputs/outputs:** VBA project part as an opaque part.
- **Edge cases:** MACROBUTTON fields do nothing (PAG-REF field catalogue).
- **OOXML mapping:** `word/vbaProject.bin` [UNVERIFIED name]; macro-enabled main content type.
- **Tier:** MVP
- **Depends on:** PAG-IO-003

### PAG-IO-006 — Templates (.dotx)
- **User task:** Create documents from templates, or save one.
- **Behavior:** Opening a `.dotx` creates an untitled document based on it (SHL-LCH-007). Save As › Word Template writes `.dotx` into the data folder's templates directory by default.
- **UI location:** File › Save As › type "Page Template (.dotx)".
- **Inputs/outputs:** Template package.
- **Edge cases:** Opening a template to edit it uses File › Open, which opens the template itself [UNVERIFIED reference mechanism].
- **OOXML mapping:** Template main content type [UNVERIFIED exact string].
- **Tier:** V1
- **Depends on:** PAG-IO-002, SHL-LCH-007

### PAG-IO-007 — OpenDocument Text (.odt)
- **User task:** Exchange documents with ODF-based applications.
- **Behavior:**
  - Reads and writes ODF 1.2/1.3 text documents.
  - Before saving, a loss report lists affected features. The reference documents these losses:
    - All tracked changes are accepted.
    - Document protection cannot be kept.
    - Bibliography and SEQ captions become plain text.
    - Tables wider than 64 columns are not supported.
    - Nested text boxes are not supported.
    - Highlighting becomes character background.
    - Style counts increase.
    - Some borders and line ends become plain lines.
    - Macros are dropped.
    - Most content controls become text.
  - The product may do better than this list. The target is an open question.
- **UI location:** File › Open / Save As (.odt).
- **Inputs/outputs:** ODF package (`content.xml`, `styles.xml`, `meta.xml`, `settings.xml`, `META-INF/manifest.xml`).
- **Edge cases:** Saving as `.odt` while keeping a `.docx` version requires saving both files.
- **OOXML mapping:** none (ODF `office:text`).
- **Tier:** V1
- **Depends on:** PAG-IO-001, PAG-IO-014

### PAG-IO-008 — Rich Text Format (.rtf)
- **User task:** Exchange formatted text with programs that only read RTF.
- **Behavior:** Opens and saves RTF, covering character and paragraph formatting, styles, lists, tables, sections, headers and footers, footnotes, pictures and fields. Features without RTF equivalents are reported before saving.
- **UI location:** File › Open / Save As (.rtf).
- **Inputs/outputs:** RTF text.
- **Edge cases:** Older RTF variants (for example the Word 4.0–6.0/95-compatible form) are read but not written.
- **OOXML mapping:** none (RTF specification version to be fixed by the Planner [UNVERIFIED version]).
- **Tier:** V1
- **Depends on:** PAG-IO-001

### PAG-IO-009 — Plain text (.txt) and encodings
- **User task:** Open or save plain text.
- **Behavior:**
  - Opening a `.txt` detects Unicode (UTF-8 or UTF-16 with a byte-order mark) automatically. Otherwise a File Conversion dialog offers Windows (Default), MS-DOS, or Other encoding with a preview.
  - Saving defaults to Unicode. Other encodings can be chosen, with a warning that characters may be lost.
  - Line-ending and line-break options are [UNVERIFIED].
- **UI location:** File › Open / Save As (.txt); File Conversion dialog.
- **Inputs/outputs:** Text.
- **Edge cases:** All formatting, objects and fields (except their results) are lost on save, with a warning.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** PAG-IO-001, XCT-LOC-001

### PAG-IO-010 — Legacy Word binary documents (.doc, .dot)
- **User task:** Open very old documents.
- **Behavior:** Word 97–2003 binary documents can be opened and converted to the document model. Saving goes to `.docx`; binary documents are never written. Unsupported binary features are dropped with a report.
- **UI location:** File › Open.
- **Inputs/outputs:** Binary → document.
- **Edge cases:** Encrypted binary documents are not supported.
- **OOXML mapping:** none ([MS-DOC] binary format [UNVERIFIED reference name]).
- **Tier:** V2
- **Depends on:** PAG-IO-002

### PAG-IO-011 — Other formats (web page, XML, older word-processor formats)
- **User task:** Save as a web page or as Word XML.
- **Behavior:** Not supported: Web Page (`.htm`), Single File Web Page (`.mht`), Word XML Document, Word 2003 XML, Works and other legacy formats, and dictionary-file exports.
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** OUT (low value for an offline office suite; PDF and ODT cover exchange needs)
- **Depends on:** PAG-IO-002

### PAG-IO-012 — Export to PDF (Page specifics)
- **User task:** Produce a PDF of a document.
- **Behavior:** Uses the shared PDF exporter (XCT-PDF-001) with Page options:
  - Range: all, current page, selection, pages.
  - Publish what: document only, or document showing markup (comments and revisions).
  - Bookmarks created from headings or from Page bookmarks (XCT-PDF-003).
  - Document structure tags for accessibility (XCT-PDF-004).
  - PDF/A (XCT-PDF-005).
- **UI location:** File › Export › Create PDF; Save As › PDF.
- **Inputs/outputs:** PDF file.
- **Edge cases:** Fields are updated per the "update fields before printing" setting. Hidden text is not exported unless it is set to print.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-PDF-001, PAG-LAY-001

### PAG-IO-013 — Open and repair; recover text
- **User task:** Recover a damaged document.
- **Behavior:** Open and Repair (Open dialog › arrow beside Open) skips damaged parts and keeps what it can, then shows a report. "Recover Text from Any File" extracts only the text, without formatting, pictures or fields, and may leave binary fragments that the user must delete.
- **UI location:** File › Open › Open and Repair; file type "Recover Text from Any File".
- **Inputs/outputs:** Untitled recovered document.
- **Edge cases:** The original file is never modified.
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** PAG-IO-001

### PAG-IO-014 — Compatibility checker and feature-loss warnings
- **User task:** Know what will be lost before saving to another format.
- **Behavior:** Before saving to `.odt`, `.rtf` or `.txt`, a checker lists features that will be lost or changed, with counts and navigation to occurrences. The user can continue or cancel.
- **UI location:** Save flow; File › Info › Check for Issues › Check Compatibility.
- **Inputs/outputs:** Issue list.
- **Edge cases:** The warning can be suppressed per document.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** PAG-IO-002

### PAG-IO-015 — Password protection of documents
- **User task:** Require a password to open the document.
- **Behavior:** File › Info › Protect Document › Encrypt with Password: type and confirm the password, then save. Opening asks for the password. Passwords are case-sensitive; the reference limits them to 15 characters for Word documents. Passwords cannot be recovered. A "password to modify" is a write-reservation setting (not encryption) set in Save As › General Options [UNVERIFIED location for Page]. Information Rights Management and sensitivity labels are OUT (online services); files that use them cannot be opened, and a message says so.
- **UI location:** File › Info › Protect Document.
- **Inputs/outputs:** Encrypted container.
- **Edge cases:** none
- **OOXML mapping:** Encrypted container as in GRD-IO-012; `w:settings/w:writeProtection` for the modify password [UNVERIFIED].
- **Tier:** V1
- **Depends on:** GRD-IO-012, PAG-IO-002

### PAG-IO-016 — Document properties
- **User task:** View and set title, author, subject, keywords and custom properties.
- **Behavior:** As GRD-IO-016. Properties feed the DocProperty, Title, Author and similar fields (PAG-REF field catalogue). Statistics (pages, words, characters) are updated on save.
- **UI location:** File › Info › Properties.
- **Inputs/outputs:** Property parts.
- **Edge cases:** none
- **OOXML mapping:** `docProps/core.xml`, `docProps/app.xml`, `docProps/custom.xml`.
- **Tier:** MVP
- **Depends on:** GRD-IO-016

## Sources
- https://support.microsoft.com/en-us/office/file-formats-for-saving-documents-88de3863-c9e5-4f89-be60-906f9065e43c
- https://support.microsoft.com/en-us/office/differences-between-the-opendocument-text-odt-format-and-the-word-docx-format-d9d51a92-56d1-4794-8b68-5efb57aebfdc
- https://support.microsoft.com/en-us/word/use-word-to-open-or-save-a-document-in-the-opendocument-text-odt-format
- https://support.microsoft.com/en-us/office/create-or-save-a-document-for-earlier-versions-of-word-8892a0fb-b3d3-4e0d-b5de-cb2cb730ef38
- https://support.microsoft.com/en-us/word/converting-documents-to-a-newer-format
- https://support.microsoft.com/en-us/word/save-a-word-document-as-a-template
- https://support.microsoft.com/en-us/help/290946/how-to-recover-text-from-any-files-by-using-the-recover-text-from-any
- https://support.microsoft.com/en-us/word/open-a-document-after-a-file-corruption-error
- https://support.microsoft.com/en-us/word/recover-your-word-files-and-documents
- https://support.microsoft.com/en-us/word/error-filename-uses-a-file-type-that-is-blocked-from-opening-in-this-version
- https://support.microsoft.com/en-us/office/save-back-up-and-recover-a-file-in-microsoft-office-a7f0a209-ad22-4212-bb53-6cd8e801a6fb
- https://support.microsoft.com/en-us/office/choose-text-encoding-when-you-open-and-save-files-60d59c21-88b5-4006-831c-d536d42fd861
- https://support.microsoft.com/en-us/word/protect-a-word-document-with-a-password
- https://support.microsoft.com/en-au/office/help-prevent-changes-to-a-final-version-of-a-file-b1af610f-f172-42c9-85fc-a178a503cc81
- https://learn.microsoft.com/en-us/office/open-xml/word/structure-of-a-wordprocessingml-document
- https://learn.microsoft.com/en-us/office/open-xml/word/working-with-paragraphs
- https://learn.microsoft.com/en-us/openspecs/office_standards/ms-docx/b839fe1f-e1ca-4fa6-8c26-5954d0abbccd
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.compatibility
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.compatibilitysetting
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.compatsettingnamevalues
- https://ecma-international.org/publications-and-standards/standards/ecma-376/
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part3-schema/OpenDocument-v1.3-os-part3-schema.html
- https://support.microsoft.com/en-us/accessibility/word/keyboard-shortcuts-in-word
