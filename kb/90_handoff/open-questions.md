---
id: OQ
title: Open questions for the Planner and product owner
app: all
tiers_present: []
related_files: [kb/00_INDEX.md, kb/90_handoff/feature-matrix.md, kb/01_scope-glossary.md, kb/02_launcher-and-shell.md, kb/40_cross-cutting.md]
sources_count: 10
---

# Open questions for the Planner and product owner

Every decision that the knowledge base deliberately did **not** take is listed here. Each entry gives:

- the context;
- the options, with no option presented as chosen;
- the main trade-offs;
- the affected feature IDs;
- an owner and a status.

All entries were answered by the product owner on 2026-11-16 ("Decision" lines). All 27 are decided.

- **Owner roles:** PO (product owner), ARCH (architect or Planner), LEGAL (licensing review), UX (design).
- **Mandatory topics:** OQ-001…OQ-008 are required by the source prompt.
- **Recording answers:** when a question is answered, the affected files must be updated, and the answer recorded here with the date.

## Mandatory topics

### OQ-001 — Target stack (language, UI toolkit, packaging)
- Context: the knowledge base specifies behavior only. The suite must be offline, portable (runs from a folder or removable drive, SHL-PRT-*), cross-platform (Windows, macOS, Linux) and lightweight.
- Options:
  1. A native UI on each OS with a shared core.
  2. One cross-platform native UI toolkit.
  3. A web-technology UI in a desktop shell.
  4. A custom-drawn UI over a 2-D graphics library.
- Trade-offs: binary size and memory; native look and accessibility APIs (XCT-ACC-002); IME and right-to-left text input (XCT-LOC-006/007); portable packaging (macOS app translocation, Linux library dependencies); licence of the toolkit.
- Affected IDs: SHL-* (all), XCT-ACC-001…007, XCT-LOC-006/007, GRD-UI-*, PAG-UI-*, DCK-UI-*.
- Owner: PO + ARCH. Status: DECIDED (2026-11-16).
- Decision: Tauri: Rust core plus HTML/CSS user interface.

### OQ-002 — Formula engine strategy (in-house vs library; licence compatibility)
- Context: Grid must evaluate 504 functions (`14_functions/*`) with reference-compatible semantics, dynamic arrays, LAMBDA, and recalculation (GRD-FX-*).
- Options:
  1. Build the engine in-house.
  2. Adopt an existing open-source engine and extend it.
  3. A hybrid: in-house parser and dependency graph, with function implementations from a library.
- Trade-offs: control over edge-case parity (error values, coercion, date rules, GRD-FX-008/039) versus time-to-market; licence compatibility with the product's own licence (copyleft versus permissive); test-suite availability; performance at a 1,048,576 × 16,384 grid.
- Affected IDs: GRD-FX-001…050, all function entries, GRD-IO-010.
- Owner: ARCH + LEGAL. Status: DECIDED (2026-11-16).
- Decision: In-house: parser, dependency graph and all function implementations written by the project.

### OQ-003 — OOXML fidelity target
- Context: the knowledge base adopts a "preserve what is not understood" rule (GRD-IO-003, PAG-IO-003, DCK-IO-003). The depth of rendering and editing fidelity is not decided.
- Options:
  1. Round-trip preservation only for unknown content; best-effort rendering.
  2. A pixel-level layout match for a defined corpus of reference documents.
  3. A tiered target per app or feature.
- Sub-questions:
  - VML-only legacy objects: render, or preserve only (PAG-IMG note).
  - Which Word compatibility-mode layout options to implement (PAG-IO-004).
  - Strict conformance reading.
  - Stale caches in opaque content after edits (GRD-CHT-024).
  - The preservation default for macro parts (GRD-IO-004, PAG-IO-005, DCK-IO-004).
- Trade-offs: test-corpus cost, layout-engine complexity, and user trust when received files look different.
- Affected IDs: GRD-IO-001…003, PAG-IO-001…004, DCK-IO-001…003, GRD-CHT-024, PAG-IMG-017.
- Owner: PO + ARCH. Status: DECIDED (2026-11-16).
- Decision: Pixel-level match on a defined corpus of reference documents (option 2).

### OQ-004 — Rendering engine for documents and slides
- Context: Page needs a text layout and pagination engine (line breaking, justification, hyphenation, tables, floating objects, footnotes). Deck needs a slide renderer and an animation compositor. All three apps need charts and DrawingML shapes.
- Options:
  1. Build the layout engine in-house on top of a text-shaping library.
  2. Adopt an existing document layout engine.
  3. Build a shared drawing core with per-app layout.
- Trade-offs: line-breaking fidelity with the reference (fonts and metrics, XCT-FNT-002); bidirectional text and complex scripts; performance on long documents (PAG-IO-001); a shared vector output path to PDF (XCT-PDF-001) and printing.
- Affected IDs: PAG-TXT-*, PAG-PAR-*, PAG-LAY-*, PAG-TBL-*, PAG-IMG-003, DCK-SLD-*, DCK-OBJ-*, DCK-ANI-*, GRD-CHT-*, XCT-PDF-001.
- Owner: ARCH. Status: DECIDED (2026-11-16).
- Decision: Hybrid web rendering: an MIT-licensed rich-text editor library for Scribe; Table grid, Slide and charts drawn by the project on DOM/canvas, using the web engine's text shaping.

### OQ-005 — Portable-mode storage location
- Context: settings, recent files, templates, themes, dictionaries and the AutoRecover data live in a data folder next to the program (SHL-PRT-001). Nothing is written outside the chosen locations (SHL-PRT-003).
- Options:
  1. Always a folder next to the executable.
  2. A next-to-executable folder, falling back to a per-user folder when the location is read-only.
  3. A user-chosen location stored in a small marker file.
- Sub-questions: macOS app translocation and read-only volumes (SHL-PRT-002); changing drive letters on portable drives (SHL-REC-004); settings file format (SHL-PRT-004); relative versus absolute links for linked objects (DCK-TBC-007, GRD-FX-017).
- Trade-offs: true portability versus OS conventions and permissions; privacy of recent-file lists.
- Affected IDs: SHL-PRT-001…004, SHL-REC-*, XCT-ASV-*, PAG-STY-013, DCK-MST-008/009.
- Owner: PO + ARCH. Status: DECIDED (2026-11-16).
- Decision: User-chosen data folder, remembered by a small marker file next to the executable (option 3).

### OQ-006 — Localized function names
- Context: the reference translates function names and argument separators per UI language. Files always store invariant English names (XCT-LOC-004/005).
- Options:
  1. English function names only, in every UI language.
  2. Localized names for selected languages.
  3. Localized names for every UI language that is shipped.
- Sub-questions: the source of the name tables (they must be the product's own translations, or data under a compatible licence); the "Error shown for unsupported or OUT functions" (`#NAME?` versus a dedicated state, from 01 §2.1); whether ENCODEURL should be reconsidered (01 §2.1).
- Trade-offs: user familiarity versus translation and test cost; mixed-language formulas pasted from the web.
- Affected IDs: XCT-LOC-003/004/005, GRD-FX-041/042/044, all function entries.
- Owner: PO + LEGAL. Status: DECIDED (2026-11-16).
- Decision: English function names only, in every UI language.

### OQ-007 — Licensing of bundled fonts (font licensing)
- Context: offline use and layout fidelity need fonts that are metric-compatible with common document fonts, a math font for equations (PAG-REF-013), and fonts for many scripts. Embedding rules for PDF and documents depend on font licences (XCT-FNT-004/005, DCK-OBJ-015).
- Options:
  1. Bundle only fonts under permissive or open font licences, including metric-compatible families.
  2. Rely on OS fonts with substitution tables.
  3. A mixed approach, with a user-installable font pack.
- Sub-questions: whether a bundled font or a same-named OS font takes precedence (XCT-FNT-003); embedding permissions in exported PDFs.
- Trade-offs: package size, licence obligations (attribution, modification rules) and layout fidelity.
- Affected IDs: XCT-FNT-001…005, PAG-REF-013, DCK-OBJ-015, DCK-MST-006.
- Owner: LEGAL + ARCH. Status: DECIDED (2026-11-16).
- Decision: Mixed: a base set of openly licensed fonts plus an optional user-installable font pack.

### OQ-008 — Final UI language(s)
- Context: the working names (Grid, Page, Deck) and every UI string must be translatable (XCT-LOC-008). The UI language selector is SHL-SET-007.
- Options:
  1. English only at MVP.
  2. English plus a fixed list of languages.
  3. Community-provided translations.
- Sub-questions: built-in style display names (PAG-STY-003); local help content (F1) authoring and translation (GRD-KEY-014); default paper size by locale (PAG-LAY-006).
- Trade-offs: translation cost, right-to-left UI mirroring, and the test matrix.
- Affected IDs: SHL-SET-007, XCT-LOC-008, PAG-STY-003, GRD-KEY-014, PAG-LAY-006.
- Owner: PO. Status: DECIDED (2026-11-16).
- Decision: Italian and English at MVP, selectable in settings.

## Architecture and platform

### OQ-009 — Process model of the suite
- Context: one launcher, three editors (SHL-LCH-001), a single running instance (SHL-WIN-004), and the behavior when the last editor window closes (SHL-WIN-001).
- Options: one process hosting all editors; the launcher spawns one process per editor; one process per document.
- Trade-offs: memory, crash isolation and cross-editor clipboard (XCT-CLP-003).
- Affected IDs: SHL-LCH-001, SHL-WIN-001/004, XCT-CLP-003, XCT-ASV-002.
- Owner: ARCH. Status: DECIDED (2026-11-16).
- Decision: One process per document.

### OQ-010 — File parsing and encryption libraries
- Context: OOXML, ODF, legacy binary formats (V2), RTF and encrypted containers must be read and written (GRD-IO, PAG-IO, DCK-IO).
- Options: in-house parsers; libraries per format; a hybrid.
- Trade-offs: licence compatibility; security hardening against malformed files; streaming for large files.
- Affected IDs: GRD-IO-001/009/011/012, PAG-IO-001/007/008/010, DCK-IO-001/005/006.
- Owner: ARCH + LEGAL. Status: DECIDED (2026-11-16).
- Decision: Permissive libraries for zip and XML; OOXML/ODF document model written by the project.

### OQ-011 — Media codecs for audio and video
- Context: Deck plays embedded audio and video; the reference recommends H.264 video with AAC audio (DCK-OBJ-012/013).
- Options: use platform media frameworks; bundle decoders; support only royalty-free codecs.
- Trade-offs: patent and licence exposure, package size, and consistent playback across OSes.
- Affected IDs: DCK-OBJ-012…014, DCK-SHW-007, DCK-IO-011.
- Owner: LEGAL + ARCH. Status: DECIDED (2026-11-16).
- Decision: System (webview) media codecs; no bundled decoders.

### OQ-012 — Image formats and decoders
- Context: the set of picture formats to render (EMF/WMF, TIFF, SVG) and the decoder libraries (PAG-IMG-001, DCK-OBJ-008).
- Options: a minimal set (PNG, JPEG, GIF, BMP, SVG); add TIFF; add EMF/WMF rendering; preserve-only for the rest.
- Trade-offs: fidelity of received documents (many use EMF), and security of decoders.
- Affected IDs: PAG-IMG-001, DCK-OBJ-008, DCK-IO-008.
- Owner: ARCH. Status: DECIDED (2026-11-16).
- Decision: PNG, JPEG, GIF, BMP, SVG rendered; EMF/WMF preserved, with stored preview shown when present.

### OQ-013 — Multi-monitor handling for presenting
- Context: Presenter View needs display detection and the assignment of the audience and presenter screens per OS (DCK-SHW-003).
- Options: OS display APIs per platform; a single-window fallback only.
- Trade-offs: reliability on projectors and mirrored displays.
- Affected IDs: DCK-SHW-002/003, DCK-UI-008.
- Owner: ARCH. Status: DECIDED (2026-11-16).
- Decision: OS display APIs, with a single-window fallback.

### OQ-014 — Keyboard binding policy across platforms
- Context: Linux bindings, the mapping of Ctrl to Cmd on macOS, KeyTips (Alt) versus desktop shortcuts, and AltGr conflicts with Ctrl+Alt bindings on European layouts.
- Options: Linux mirrors Windows; Linux follows desktop conventions; user-switchable keymaps (GRD-KEY-015).
- Trade-offs: muscle memory versus platform conventions.
- Affected IDs: GRD-KEY-001/014, PAG-KEY-001, DCK-KEY-001.
- Owner: UX. Status: DECIDED (2026-11-16).
- Decision: User-selectable keymap scheme.

## Scope and tier confirmations

### OQ-015 — Tracked changes at MVP
- Context: tracked changes are MVP so that received documents are displayed correctly and changes can be accepted or rejected (PAG-REV-002…004). Recording is costly.
- Options: full tracked changes at MVP; display plus accept/reject at MVP with recording in V1; everything in V1.
- Trade-offs: fidelity versus MVP cost.
- Affected IDs: PAG-REV-002/003/004.
- Owner: PO. Status: DECIDED (2026-11-16).
- Decision: MVP shows tracked changes and accepts/rejects them; recording revisions is V1.

### OQ-016 — Animations in the MVP slide show
- Context: animation editing is V1 (DCK-ANI-001). The open question is whether the MVP show plays the animations of received decks, or shows each slide in its final state.
- Options: play received animations at MVP with a basic effect set; show final states at MVP.
- Trade-offs: audience experience for received decks versus the size of the timeline engine at MVP.
- Affected IDs: DCK-ANI-001…003, DCK-SHW-001.
- Owner: PO. Status: DECIDED (2026-11-16).
- Decision: MVP shows each slide in its final state; animation playback and editing in V1.

### OQ-017 — Confirm OUT decisions with user impact
- Context: these items are OUT, each with a stated reason:
  - Grammar and style checking (PAG-REV-010).
  - E-mail merge (PAG-REF-016).
  - Video export (DCK-IO-011).
  - SmartArt editing (PAG-IMG-017, DCK-TBC-010).
  - Map charts (GRD-CHT-017).
  - Online pictures, icons and 3-D models (PAG-IMG-002, DCK-OBJ-016).
  - Live captions (DCK-SHW-011).
  - Co-authoring (PAG-REV-013).
- Options: confirm all; move individual items to V2 with an offline design.
- Trade-offs: scope versus user expectations from the reference.
- Affected IDs: as listed.
- Owner: PO. Status: DECIDED (2026-11-16).
- Decision: Implement ALL listed features instead of OUT (grammar, e-mail merge, video export, SmartArt, map charts, online pictures/icons, live captions, co-authoring). Clarified 2026-11-16: online-dependent features are optional modules, off by default, enabled explicitly in settings, and use the network only when the user triggers them; everything else stays offline.

## Content and intellectual property

### OQ-018 — Product-original built-in content
- Context: built-in content must not copy the reference: themes, color palettes, font pairings, table and chart styles, slide layouts and templates, style sets, header and footer designs, page-number designs, watermark presets, art borders, textures, Quick Tables, and animation and transition effect names.
- Options: commission original designs; adopt openly licensed design sets; ship a minimal set at MVP.
- Trade-offs: visual quality versus IP risk and cost; how received preset IDs map to the product's own effects (DCK-ANI note).
- Affected IDs: GRD-FMT-016/018, GRD-CHT-022, PAG-STY-012/014, PAG-LAY-010/011/013/014/015, PAG-TBL-001/008, DCK-MST-004/009, DCK-TBC-003, DCK-ANI-002/008.
- Owner: PO + UX + LEGAL. Status: DECIDED (2026-11-16).
- Decision: Original Anacleth designs (watercolor on paper; light blue Scribe, light green Table, light orange Slide).

### OQ-019 — Citation styles data
- Context: the bibliography needs formatting rules per citation style (PAG-REF-010).
- Options: write the product's own rules for a few styles; adopt openly licensed style definitions (check the licence terms); defer the feature beyond V2.
- Trade-offs: coverage versus licence obligations.
- Affected IDs: PAG-REF-010.
- Owner: LEGAL + PO. Status: DECIDED (2026-11-16).
- Decision: Own rules for APA and MLA, in V2.

### OQ-020 — Hyphenation patterns and dictionaries
- Context: offline spelling dictionaries (XCT-SPL-001) and hyphenation patterns (PAG-PAR-011) are needed per language.
- Options: bundle openly licensed dictionaries and patterns for selected languages; download packs into the data folder by hand (no network from the product); no hyphenation.
- Trade-offs: licence terms, package size, and layout differences from documents created with automatic hyphenation.
- Affected IDs: XCT-SPL-001, PAG-PAR-011, PAG-TXT-006.
- Owner: LEGAL + PO. Status: DECIDED (2026-11-16).
- Decision: Openly licensed Italian and English dictionaries bundled, plus the ability to add new dictionaries obtained online.

## Behavior details deferred by feature files

### OQ-021 — Grid calculation and data details
- Context: the following behavior details are deferred:
  - Pasting between 1900 and 1904 date-system workbooks (GRD-FX-040).
  - Keeping cached results of unknown or OUT functions, versus recalculating them to an error (GRD-FX-047).
  - A save-time warning for mixed `@`/array formulas for older readers (GRD-FX-029).
  - The CHAR/CODE character set for codes 128–255.
  - Locale-sensitive TEXT() format codes.
  - INFO("release"/"osversion"/"system") values on Linux.
  - Complex-number residue formatting (engineering functions).
  - The column-width unit and pixel conversion, and the default theme when a file has none (GRD-FMT-011/017).
- Options: per item, follow the reference exactly; or use a documented product rule.
- Trade-offs: compatibility versus platform independence.
- Affected IDs: GRD-FX-029/040/047, GRD-FMT-011/017, function entries CHAR, CODE, TEXT, INFO, IM* functions.
- Owner: ARCH. Status: DECIDED (2026-11-16).
- Decision: Follow Excel wherever possible; documented rule where behavior is OS-dependent.

### OQ-022 — Grid file and exchange details
- Context: CSV encoding detection and line endings (GRD-IO-006/008); ODF export of functions without an OpenFormula equivalent (GRD-IO-009/010); and how to warn about stale caches in preserved content (GRD-IO-003).
- Options: per item, follow the reference; use the product's own rule; ask the user each time.
- Trade-offs: interoperability versus predictability.
- Affected IDs: GRD-IO-003/006/008/009/010.
- Owner: ARCH. Status: DECIDED (2026-11-16).
- Decision: Automatic detection (UTF-8, CRLF, locale separator, loss and staleness warnings); ask the user when detection is ambiguous.

### OQ-023 — Chart rendering and styles
- Context: whether to reproduce the reference's chart styles or render with the product's own style set, and the notice shown for unsupported chart types (GRD-CHT-022/024).
- Options: approximate reference styles from file data; a product style set; a mix of both.
- Trade-offs: look of received charts versus IP and effort.
- Affected IDs: GRD-CHT-022/024, DCK-TBC-005, PAG-IMG-019.
- Owner: UX + ARCH. Status: DECIDED (2026-11-16).
- Decision: Always Anacleth chart style, also for charts in received files.

### OQ-024 — Page layout details
- Context: book-fold imposition in the product's print and PDF pipeline, versus the printer driver (PAG-LAY-004); the default paper size (PAG-LAY-006, see OQ-008); and resolving style properties (toggle properties) against ECMA-376 Part 1 before implementation (PAG-STY intro).
- Options: per item as described in the feature files.
- Trade-offs: control versus OS printing features.
- Affected IDs: PAG-LAY-004/006, PAG-STY-001.
- Owner: ARCH. Status: DECIDED (2026-11-16).
- Decision: Default paper size from the locale; booklet imposition always done by the product (PDF and print), never by the printer driver.

### OQ-025 — ODF and RTF fidelity for Page and Deck
- Context: the reference documents losses when saving ODT, and warns of losses for ODP. The product's own target and the RTF specification version to support are open (PAG-IO-007/008, DCK-IO-005).
- Options: match the reference loss list; aim for higher fidelity; limit to core content.
- Trade-offs: effort versus interoperability with ODF suites.
- Affected IDs: PAG-IO-007/008, DCK-IO-005, GRD-IO-009.
- Owner: PO + ARCH. Status: DECIDED (2026-11-16).
- Decision: Maximum fidelity for ODT, ODP and RTF.

### OQ-026 — Ratify product-decision defaults recorded in feature files
- Context: these feature entries contain defaults marked "[product decision]". They are stated so that the specification is complete, but they need ratification: SHL-REC-001, SHL-SET-002, SHL-WIN-001, XCT-LOC-008, XCT-FNT-003, GRD-UI-009, GRD-FX-040, GRD-CHT-024, GRD-KEY-002, GRD-KEY-009, GRD-KEY-016 (and the Linux mapping in GRD-KEY header), GRD-IO-003, GRD-IO-006, GRD-IO-008, PAG-UI-001, PAG-TXT-013, PAG-STY-001, PAG-LAY-004, PAG-LAY-006, PAG-LAY-013, PAG-LST-006, PAG-REV-008, PAG-REV-011, PAG-KEY-001 (and the Linux mapping in PAG-KEY header), PAG-IO-001, PAG-IO-002, DCK-SLD-003, DCK-TBC-001, DCK-TBC-004, DCK-TBC-007, DCK-TBC-009, DCK-ANI-001, DCK-ANI-011 (and the fallback rule in DCK-ANI header), DCK-KEY-008 (and the Linux mapping in DCK-KEY header), DCK-IO-001.
- Options: ratify each default; replace it with another rule; turn it into a user setting.
- Trade-offs: specification completeness versus product-owner control.
- Affected IDs: as listed.
- Owner: PO. Status: DECIDED (2026-11-16).
- Decision: Every '[product decision]' default becomes a user-configurable setting where possible.

### OQ-027 — Smaller shell and cross-cutting details
- Context: the following details are deferred:
  - Optional, user-triggered file-association registration (SHL-LCH-004).
  - The default length of the recent-files list (SHL-REC-001).
  - The author fallback when the user name is empty (SHL-SET-002).
  - The size-confirmation limit for cross-editor paste (XCT-CLP-003).
  - Backup-copy naming (XCT-ASV-004).
  - The fallback for atomic save on file systems without atomic replace (XCT-ASV-005).
  - Local help content scope (GRD-KEY-014, GRD-UI-009).
- Options: per item as described in the feature files.
- Trade-offs: small UX and robustness choices.
- Affected IDs: SHL-LCH-004, SHL-REC-001, SHL-SET-002, XCT-CLP-003, XCT-ASV-004/005, GRD-KEY-014, GRD-UI-009.
- Owner: UX + ARCH. Status: DECIDED (2026-11-16).
- Decision: (a) file associations only on explicit request from Settings; (b) recent files: 10 by default, adjustable (0 disables the list); (c) empty user name: use the OS account name and show a reminder at the first save; (d) cross-app paste asks for confirmation above 50 MB; (e) backup copies of the previous version go to the data folder (`backup/`, file name plus date and time), off by default; (f) when atomic replace is not available: temporary copy of the old file, then overwrite, then delete the copy; (g) help: tooltips and short in-dialog explanations, plus a link to an online guide (optional online module, off by default); during development the documentation is written locally in the repository and published later with the README (GitHub or GitLab, to be decided).

## Sources
- https://ecma-international.org/publications-and-standards/standards/ecma-376/
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html
- https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part3-schema/OpenDocument-v1.3-os-part3-schema.html
- https://support.microsoft.com/en-us/office/excel-specifications-and-limits-1672b34d-7043-467e-8e27-269d656771c3
- https://support.microsoft.com/en-us/office/embed-fonts-in-documents-or-presentations-cb3982aa-ea76-4323-b008-86670f222dbc
- https://support.microsoft.com/en-gb/office/insert-and-play-a-video-file-from-your-computer-f3fcbd3e-5f86-4320-8aea-31bff480ed02
- https://support.microsoft.com/en-us/office/differences-between-the-opendocument-text-odt-format-and-the-word-docx-format-d9d51a92-56d1-4794-8b68-5efb57aebfdc
- https://support.microsoft.com/en-us/word/control-hyphenation
- https://support.microsoft.com/en-us/word/converting-documents-to-a-newer-format
- https://support.microsoft.com/en-us/powerpoint/present-with-real-time-automatic-captions-or-subtitles-in-powerpoint
