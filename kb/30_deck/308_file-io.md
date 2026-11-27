---
id: DCK-IO
title: Deck file input/output, export and printing
app: deck
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/10_grid/18_file-io.md, kb/20_page/210_file-io.md, kb/40_cross-cutting.md, kb/30_deck/306_slideshow-presenter-view.md, kb/30_deck/302_masters-themes.md]
sources_count: 23
---

# Deck file input/output, export and printing

Native format: OOXML PresentationML (`.pptx`). Secondary format: OpenDocument Presentation (`.odp`). Exports: PDF (XCT-PDF-001) and slide images. The preservation rule is the same as in Grid and Page (GRD-IO-003, PAG-IO-003).

**Planner note:**
- A `.pptx` package is resolved from the presentation part through relationships: slide masters, layouts, slides, notes slides, the notes and handout masters, theme(s), media, charts with embedded workbooks, comments, presentation properties, view properties and table styles.
- Part file names are conventional, not mandatory.
- PowerPoint-specific extensions are documented in [MS-PPTX] [UNVERIFIED that it was consulted for this file].

### DCK-IO-001 — Open .pptx presentations
- **User task:** Open presentations received from others.
- **Behavior:** Reads the package into the presentation model (DCK-SLD-001, DCK-MST-001), with slides, layouts, masters, themes, notes, comments, media, charts, tables, timing and transitions. Both transitional and strict conformance are accepted (the reference can save "Strict Open XML Presentation"). Unknown parts and extensions are retained (DCK-IO-003).
- **UI location:** File › Open (SHL-LCH-003).
- **Inputs/outputs:** `.pptx` → presentation.
- **Edge cases:**
  - Large media-heavy files load media lazily [product decision].
  - "Picture presentations" (each slide stored as a picture) open as slides that contain one picture each.
  - Embedded fonts are used if their permissions allow it (XCT-FNT-004).
- **OOXML mapping:** `[Content_Types].xml`, `_rels/.rels` → `p:presentation` and its relationships; `docProps/*`.
- **Tier:** MVP
- **Depends on:** SHL-LCH-003, DCK-SLD-001

### DCK-IO-002 — Save .pptx presentations
- **User task:** Save work in the standard format.
- **Behavior:** Writes a valid transitional package, including all parts listed in the Planner note. Safe save applies (XCT-ASV-005). Save As also offers Template (`.potx`, DCK-MST-009) and Show (`.ppsx`, DCK-SHW-012).
- **UI location:** File › Save (Ctrl+S), Save As (F12).
- **Inputs/outputs:** Presentation → `.pptx`.
- **Edge cases:** Unused masters and layouts are kept or dropped according to their preserve flags (DCK-MST-003).
- **OOXML mapping:** As DCK-IO-001.
- **Tier:** MVP
- **Depends on:** DCK-IO-001, XCT-ASV-005

### DCK-IO-003 — Preservation of unsupported content
- **User task:** Edit a sophisticated deck without losing what the product cannot edit.
- **Behavior:** Kept unchanged:
  - SmartArt, OLE objects, ink, zoom objects.
  - Unsupported transitions and animation presets, which play with fallbacks.
  - Custom XML, tags, add-in data.
  - Unknown extensions and `mc:AlternateContent`.

  An info bar lists what is preserved but not editable.
- **UI location:** Info bar on open.
- **Inputs/outputs:** Opaque parts and elements.
- **Edge cases:** Deleting a slide removes its opaque parts. Digital signatures become invalid after any save.
- **OOXML mapping:** Any part; `mc:Ignorable`, `mc:AlternateContent`.
- **Tier:** MVP
- **Depends on:** DCK-IO-001, GRD-IO-003

### DCK-IO-004 — Macro-enabled presentations and add-ins
- **User task:** Open a presentation that contains macros.
- **Behavior:** `.pptm`, `.potm` and `.ppsm` files open with macros disabled and never run. The VBA part is kept byte for byte when saving to a macro-enabled type, and dropped after a warning when saving to `.pptx`. Add-ins (`.ppam`) are OUT.
- **UI location:** Info bar; Save As type list.
- **Inputs/outputs:** VBA part as an opaque part.
- **Edge cases:** Action settings that run macros do nothing (DCK-SHW-008).
- **OOXML mapping:** `ppt/vbaProject.bin` [UNVERIFIED name]; macro-enabled content types.
- **Tier:** MVP
- **Depends on:** DCK-IO-003

### DCK-IO-005 — OpenDocument Presentation (.odp)
- **User task:** Exchange presentations with ODF-based applications.
- **Behavior:** Reads and writes ODF 1.2/1.3 presentations: slides, master pages, layouts (presentation styles), text, shapes, images, tables, charts, notes, transitions and basic animations. Before saving, a loss report lists affected features; the reference warns that some information may be lost.
- **UI location:** File › Open / Save As (.odp).
- **Inputs/outputs:** ODF package.
- **Edge cases:** Animation and transition presets without ODF equivalents become simple effects. Embedded media are kept as package files.
- **OOXML mapping:** none (ODF `office:presentation`, `draw:page`, `style:master-page`, `presentation:notes`).
- **Tier:** V1
- **Depends on:** DCK-IO-001, DCK-IO-010

### DCK-IO-006 — Legacy binary presentations (.ppt, .pps, .pot)
- **User task:** Open very old presentations.
- **Behavior:** PowerPoint 97–2003 binary files can be opened and converted. They are saved as `.pptx` and never written in binary.
- **UI location:** File › Open.
- **Inputs/outputs:** Binary → presentation.
- **Edge cases:** Encrypted binary files are not supported.
- **OOXML mapping:** none ([MS-PPT] binary format [UNVERIFIED reference name]).
- **Tier:** V2
- **Depends on:** DCK-IO-002

### DCK-IO-007 — Export to PDF (Deck specifics)
- **User task:** Share a deck as a PDF.
- **Behavior:** Uses the shared PDF exporter (XCT-PDF-001) with Deck options:
  - Range: all, current slide, selection, or from–to.
  - Publish what: slides, handouts (with slides per page), notes pages, or outline view.
  - Frame slides; include hidden slides; include comments and ink.
  - Document properties and document structure tags (XCT-PDF-004).
  - PDF/A (XCT-PDF-005).
  - Optimize for standard or minimum size.

  Hyperlinks are preserved in the PDF.
- **UI location:** File › Export › Create PDF; Save As › PDF.
- **Inputs/outputs:** PDF file.
- **Edge cases:** Animations and transitions are not exported. Each slide is exported in its final state.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** XCT-PDF-001, DCK-SLD-001

### DCK-IO-008 — Export slides as images
- **User task:** Use slides as pictures elsewhere.
- **Behavior:** Export or Save As offers PNG, JPEG, GIF, TIFF, BMP or SVG [UNVERIFIED SVG], for the current slide or every slide (one file per slide, in a folder), with a chosen width and height. Copying a slide or object as a picture is also possible.
- **UI location:** File › Export › Change File Type; Save As picture types.
- **Inputs/outputs:** Image files.
- **Edge cases:** EMF/WMF export is OUT (Windows-specific vector formats).
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** DCK-SLD-001

### DCK-IO-009 — Printing slides, notes, handouts and outline
- **User task:** Print the presentation for review or handouts.
- **Behavior:**
  - Print uses the shared print view (XCT-PRN-001) with Deck settings:
    - Print layout: full page slides, notes pages, outline (text only), or handouts with 1, 2, 3 (with note lines), 4, 6 or 9 slides per page, horizontal or vertical.
    - Frame slides, scale to fit paper (both stored in the file), high quality, print comments and ink [UNVERIFIED labels for the last two].
    - Print hidden slides.
    - Color, grayscale, or pure black and white.
    - "Print slide numbers on handouts", which is on by default.
  - Handout and notes layouts follow their masters (DCK-MST-010/011).
- **UI location:** File › Print.
- **Inputs/outputs:** Printed pages.
- **Edge cases:** Grayscale rendering uses each object's black-and-white mode [UNVERIFIED].
- **OOXML mapping:** `p:presentationPr/p:prnPr` (`@prnWhat` slides | handouts1 | handouts2 | handouts3 | handouts4 | handouts6 | handouts9 | notes | outline, `@clrMode`, `@frameSlides`, `@hiddenSlides`, `@scaleToFitPaper`).
- **Tier:** V1
- **Depends on:** XCT-PRN-001, DCK-MST-010

### DCK-IO-010 — Compatibility checker and feature-loss warnings
- **User task:** Know what will be lost before saving to `.odp` or exporting.
- **Behavior:** Lists features that will be lost or changed, with counts and links to the affected slides. The user can continue or cancel.
- **UI location:** Save flow; File › Info › Check for Issues › Check Compatibility.
- **Inputs/outputs:** Issue list.
- **Edge cases:** The warning can be suppressed per document.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** DCK-IO-002

### DCK-IO-011 — Export as video, web page or outline
- **User task:** Turn a deck into a video, a web page or an RTF outline.
- **Behavior:** Not supported:
  - Video export (MP4, WMV, MOV): this needs video encoders, which raise codec licensing concerns.
  - Web Page and Single File Web Page.
  - PowerPoint XML Presentation.
  - XPS.
  - Picture presentation saving.

  Outline/RTF export is V2 (Outline view text to RTF, through PAG-IO-008).
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** OUT (video encoding licensing and stack weight; web and XPS formats are low value offline)
- **Depends on:** DCK-IO-002

### DCK-IO-012 — Password protection and document properties
- **User task:** Protect a deck and set its properties.
- **Behavior:** Encrypt with Password and the modify password work as in Page (PAG-IO-015). Mark as Final works as in PAG-REV-009. Document properties work as in GRD-IO-016. Sensitivity labels and IRM are OUT.
- **UI location:** File › Info.
- **Inputs/outputs:** Encrypted container; property parts.
- **Edge cases:** none
- **OOXML mapping:** As GRD-IO-012 and GRD-IO-016.
- **Tier:** V1
- **Depends on:** PAG-IO-015, GRD-IO-016

## Sources
- https://support.microsoft.com/en-us/office/file-formats-that-are-supported-in-powerpoint-252c6fa0-a4bc-41be-ac82-b77c9773f9dc
- https://support.microsoft.com/en-us/powerpoint/training/save-powerpoint-presentations-as-pdf-files
- https://support.microsoft.com/en-us/powerpoint/export-a-presentation
- https://support.microsoft.com/en-us/office/collab-files/save-or-convert-to-pdf-or-xps-in-office-desktop-apps
- https://support.microsoft.com/en-us/powerpoint/training/print-your-powerpoint-slides-handouts-or-notes
- https://support.microsoft.com/en-us/office/print-your-handouts-notes-or-slides-91c62c83-9032-497c-ab76-cae8f3e1a402
- https://support.microsoft.com/en-us/office/use-a-screen-reader-to-print-presentations-in-powerpoint-7e8ece9f-7b35-4036-b6fd-8d7ba0f78bf4
- https://support.microsoft.com/en-US/PowerPoint/create-and-print-a-presentation-in-outline-view
- https://support.microsoft.com/en-us/office/export-your-powerpoint-for-mac-presentation-as-a-different-file-format-0547523c-56c4-4799-b5f7-6257907c09ee
- https://support.microsoft.com/en-us/office/save-a-slide-as-an-image-or-as-a-separate-presentation-file-58a32e76-2026-431c-9d2b-e8312e49dae7
- https://support.microsoft.com/en-us/powerpoint/start-a-presentation-automatically-with-a-powerpoint-show
- https://support.microsoft.com/en-us/powerpoint/create-and-save-a-powerpoint-template
- https://support.microsoft.com/en-us/office/embed-fonts-in-documents-or-presentations-cb3982aa-ea76-4323-b008-86670f222dbc
- https://support.microsoft.com/en-us/word/protect-a-word-document-with-a-password
- https://support.microsoft.com/en-au/office/help-prevent-changes-to-a-final-version-of-a-file-b1af610f-f172-42c9-85fc-a178a503cc81
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.presentation
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.presentationproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.slidemasteridlist
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.notesmasteridlist
- https://ecma-international.org/publications-and-standards/standards/ecma-376/
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part3-schema/OpenDocument-v1.3-os-part3-schema.html
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.printingproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.printoutputvalues
