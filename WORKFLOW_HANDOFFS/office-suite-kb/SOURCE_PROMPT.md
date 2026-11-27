# Source Prompt (direct user entry, 2026-11-16)

Supplied by the user in chat as the reviewed implementation prompt for this task.
Entered the workflow directly at the Planner stage; no Promptizer/Prompter stage was run.
Reproduced verbatim below. It is the authoritative statement of requirements for `plan.r1.json`.

---

Objective: Produce an indexed, self-contained Markdown knowledge base that fully specifies the features, user tasks and screen layout of a lightweight, offline, cross-platform office suite (spreadsheet, word processor, presentation editor) modeled on Microsoft Excel, Word and PowerPoint. The knowledge base will be the sole functional input for a downstream pipeline (Prompter → Planner → Executor) that will design and build the app. Deliverable is research and specification only. Write no application code.

Context:
- Target product: one portable, standalone desktop app. At startup a launcher lets the user pick Spreadsheet, Document or Presentation.
- Platforms: Windows, macOS, Linux. Portable means no installer, no admin rights, and all settings/data kept next to the executable or in a user-chosen folder.
- Hard constraints: fully offline. No cloud, no account, no telemetry, no network calls, no co-authoring, no AI/Copilot features.
- "Light" means a curated subset of features, prioritized by tier, not feature parity.
- Spreadsheet is the primary focus. Formula and function coverage must be the most exhaustive part of the knowledge base.
- The tech stack is NOT decided. Do not choose one. Record stack-relevant implications (e.g. formula engine complexity, OOXML parsing, font rendering) as notes for the Planner.

Requirements:
1. Sources. Use authoritative references only: Microsoft Support / Office documentation (function reference, feature docs, keyboard shortcuts), ECMA-376 / ISO/IEC 29500 (OOXML), OASIS OpenFormula (ODF 1.2+ Part 2), and LibreOffice Help as a cross-check. Every file ends with a "Sources" section listing URLs. Mark any claim you could not verify as [UNVERIFIED]. Never invent functions, arguments, shortcuts or UI locations. Verify function counts against the official per-category lists.
2. IP hygiene. Describe behavior functionally, in your own words. Do not copy documentation prose, screenshots, icons or ribbon artwork. Use Microsoft product names only to describe compatibility or reference behavior. Use the working app names "Grid" (spreadsheet), "Page" (document) and "Deck" (presentation).
3. Output tree (exact paths):
   kb/
   ├── 00_INDEX.md                        # master index: every file, every feature ID, tier counts
   ├── 01_scope-glossary.md               # scope, out-of-scope list, glossary, tier definitions
   ├── 02_launcher-and-shell.md           # launcher, recent files, settings, portable storage layout
   ├── 10_grid/
   │   ├── 10_ui-layout.md                # ribbon tabs/groups, formula bar, name box, sheet tabs, status bar, panes, context menus + ASCII wireframes
   │   ├── 11_cell-model-data-entry.md    # value types, autofill, number formats, fill series, paste special
   │   ├── 12_formatting.md               # cell/row/column formatting, styles, conditional formatting
   │   ├── 13_formula-engine.md           # grammar, operators + precedence, A1/R1C1, absolute/relative/mixed refs, 3D refs, named ranges, structured refs, error values (#N/A, #REF!, #VALUE!, #DIV/0!, #NAME?, #NUM!, #NULL!, #SPILL!, #CALC!), implicit intersection, dynamic arrays/spill, recalculation model + dependency graph, volatile functions, circular refs/iterative calc, date serial system (1900 vs 1904, 1900 leap-year bug)
   │   ├── 14_functions/                  # one file per category: math-trig, statistical, logical, text, date-time, lookup-reference, financial, information, engineering, database, dynamic-array-and-lambda, compatibility
   │   ├── 15_data-tools.md               # sort, filter/autofilter, tables, data validation, find/replace, remove duplicates, text-to-columns, freeze panes, grouping/outline, pivot tables (tier separately)
   │   ├── 16_charts.md                   # chart types, elements, data binding, sparklines
   │   ├── 17_shortcuts.md
   │   └── 18_file-io.md                  # .xlsx/.csv/.ods read/write, what is preserved vs dropped
   ├── 20_page/                           # same pattern: ui-layout, text-and-paragraph, styles, page-layout-sections, tables, images-shapes, lists, references (TOC, footnotes, captions, fields), review (comments, track changes), shortcuts, file-io (.docx/.odt/.rtf/.txt/.pdf export)
   ├── 30_deck/                           # same pattern: ui-layout, slides-and-layouts, masters-themes, text-shapes-images, tables-charts, transitions-animations, slideshow-presenter-view, shortcuts, file-io (.pptx/.odp/.pdf export)
   ├── 40_cross-cutting.md                # undo/redo, clipboard across apps, print + PDF export, autosave/crash recovery, i18n/locale (decimal separators, function-name localization, e.g. Italian SOMMA vs SUM), accessibility, fonts
   └── 90_handoff/
       ├── feature-matrix.md              # all feature IDs × app × tier × dependencies, one table
       └── open-questions.md              # decisions the Planner must make; never resolve them silently
4. Feature entry schema (all non-function files), one block per feature:
   ID (e.g. GRD-FMT-012, PAG-REV-003, DCK-ANI-007) | Name | User task it serves | Behavior (precise, testable) | UI location (tab › group › control, context menu, shortcut) | Inputs/outputs | Edge cases | OOXML element/part it maps to | Tier | Depends on (IDs)
5. Function entry schema (14_functions/*), one row/block per function:
   Name | Category | Syntax with argument names | Argument types, optional/default | Return type | Semantics | Errors raised and when | Array/spill behavior | Volatile Y/N | Introduced in (Excel version) | OpenFormula equivalent or "none" | Example with expected result | Tier
6. Tiers: MVP (needed for a credible light app), V1, V2, OUT (with reason). In 01_scope-glossary.md, give a one-paragraph rationale for where the MVP line falls. OUT by default: VBA/macros, Power Query/Power Pivot, cube functions, web/network functions (WEBSERVICE, FILTERXML, STOCKHISTORY, IMAGE with URL), cloud data types, co-authoring, Copilot, add-ins, embedded OLE editing.
7. UI layout: for each app, give a textual description plus ASCII wireframes of (a) the main window, (b) the ribbon tab structure, (c) the key dialogs/panes (Grid: Format Cells, Insert Function, Conditional Formatting manager; Page: Paragraph, Styles pane; Deck: slide sorter, presenter view). Mark which elements belong to the MVP.
8. Machine-readability for the downstream agents: every file starts with YAML front matter (id, title, app, tiers_present, related_files, sources_count). Keep each file under ~800 lines and split further if needed. Feature IDs are stable and unique. Cross-references use IDs, never page numbers.
9. 90_handoff/open-questions.md must include at least: target stack, formula engine strategy (in-house vs existing library, license compatibility), OOXML fidelity target, rendering engine for documents/slides, portable-mode storage location, localized function names, licensing of bundled fonts.

Assumptions:
- Knowledge base language is English, matching the downstream agents. The final UI language is not decided and goes in open questions.
- Native save format is OOXML (.xlsx/.docx/.pptx), with ODF as secondary. Both are open ISO standards, so interoperability is legitimate.
- Excel 365 behavior is the reference baseline. Behavior differences in older versions are noted only when they affect file compatibility.
- If web access is unavailable, stop and report this rather than writing from memory.

Acceptance criteria:
- All files in the tree exist and have valid front matter. 00_INDEX.md links every file and lists every feature ID.
- Each function category file covers every function in the official category list, and the count matches the source (state the count in the file header).
- Every feature/function has a tier. The MVP set is internally consistent: no MVP item depends on a non-MVP item.
- feature-matrix.md row count equals the total number of feature IDs across all files.
- No verbatim copying of source documentation. Every unverified claim is tagged [UNVERIFIED].
- No code, no stack choice, and no silently resolved open decisions.

Expected response format: Write all files to disk under kb/. Then reply with only: (1) the final file tree with line counts, (2) a coverage table (app × tier × feature count, plus total function count per category), (3) the list of [UNVERIFIED] items, (4) a pointer to open-questions.md. No other prose.
