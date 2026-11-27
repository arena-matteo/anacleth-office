# PLAN: Office-suite functional knowledge base (task `office-suite-kb`, revision 1)

Human-readable view of `plan.r1.json`, which is the authoritative version. Decision record: `THINK.md`. **Approval: PENDING.**

## Task Class
Substantial / multi-step: about 45 output files across three apps, more than 450 externally verified function entries, and cross-file invariants (THINK.md §2).

## Context and Scope
- In scope: create `kb/` (new) and `WORKFLOW_HANDOFFS/office-suite-kb/` (task artifacts).
- Out of scope: application code, stack selection, resolving open decisions, modifying template files (agents/, instructions/, skills/, README.md), installing anything other than the validator runtime authorised in H2.
- Context budget: ≤60% per Executor session; hand off near 50%. Labeled estimate: each function-category step is the heaviest, because of web fetches (≈35-50%).

## Output tree
```text
kb/
├── 00_INDEX.md
├── 01_scope-glossary.md
├── 02_launcher-and-shell.md
├── 10_grid/  10_ui-layout 11_cell-model-data-entry 12_formatting 13_formula-engine 15_data-tools 16_charts 17_shortcuts 18_file-io (.md)
│   └── 14_functions/  math-trig statistical logical text date-time lookup-reference financial information
│                      engineering database compatibility dynamic-array-and-lambda (.md, or -1/-2/... parts if > 800 lines)
├── 20_page/  200_ui-layout 201_text-and-paragraph 202_styles 203_page-layout-sections 204_tables 205_images-shapes
│             206_lists 207_references 208_review 209_shortcuts 210_file-io (.md)   [ASSUMPTION THINK §3E]
├── 30_deck/  300_ui-layout 301_slides-and-layouts 302_masters-themes 303_text-shapes-images 304_tables-charts
│             305_transitions-animations 306_slideshow-presenter-view 307_shortcuts 308_file-io (.md)  [ASSUMPTION THINK §3E]
├── 40_cross-cutting.md
└── 90_handoff/  feature-matrix.md  open-questions.md
```

## Entry formats
```text
---
id: GRD-FMT            # file id = AREA code, or a short slug for non-feature files
title: ...
app: grid | page | deck | shell | cross-cutting | all
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/...]
sources_count: N
# function files only:
function_count: N
category_total: N      # official count, list URL cited in the header paragraph
---

### GRD-FMT-012 — <Name>
- **User task:** ...
- **Behavior:** ...            (precise, testable)
- **UI location:** Tab › Group › Control; context menu; shortcut
- **Inputs/outputs:** ...
- **Edge cases:** ...
- **OOXML mapping:** part / element (e.g. xl/styles.xml › cellXfs)
- **Tier:** MVP | V1 | V2 | OUT (reason)
- **Depends on:** GRD-FX-001, XCT-UND-001 | none

### VLOOKUP
- **Category:** / **Syntax:** / **Arguments:** / **Returns:** / **Semantics:** / **Errors:** /
  **Array/spill:** / **Volatile:** / **Introduced:** / **OpenFormula:** / **Example:** / **Tier:**
  (one bullet line each, in this order)

## Sources
- https://...
```

## Global checks (run from the workspace root)
```text
TREE-CHECK      for f in <every path in Output tree>; do test -f "$f" || echo MISSING $f; done   (function parts: ls kb/10_grid/14_functions/<cat>*.md)
INDEX-CHECK     comm -23 <(grep -rhoE '^### (SHL|XCT|GRD|PAG|DCK)-[A-Z]{2,4}-[0-9]{3}' kb | cut -c5- | sort -u) \
                         <(grep -oE '(SHL|XCT|GRD|PAG|DCK)-[A-Z]{2,4}-[0-9]{3}' kb/00_INDEX.md | sort -u)        -> empty
                for f in $(find kb -name '*.md' ! -name 00_INDEX.md); do grep -q "${f#kb/}" kb/00_INDEX.md || echo UNLINKED $f; done -> empty
TIER-CHECK      per file: count('^### ') == count('^- \*\*Tier:\*\* (MVP|V1|V2|OUT)')
MVP-CLOSURE     awk -F'|' '$2~/[A-Z]{3}-[A-Z]+-[0-9]{3}/{id=$2;gsub(/ /,"",id);t=$5;gsub(/ /,"",t);T[id]=t;D[id]=$6}
                  END{for(i in D)if(T[i]=="MVP"){n=split(D[i],a,/[ ,;]+/);for(j=1;j<=n;j++)if(a[j]~/-[0-9]{3}$/&&T[a[j]]!="MVP")print i" -> "a[j]" ("T[a[j]]")"}}' \
                  kb/90_handoff/feature-matrix.md                                                         -> empty
MATRIX-COUNT    grep -rhoE '^### (SHL|XCT|GRD|PAG|DCK)-[A-Z]{2,4}-[0-9]{3}' kb | sort -u | wc -l  ==
                grep -cE '^\| (SHL|XCT|GRD|PAG|DCK)-[A-Z]{2,4}-[0-9]{3} ' kb/90_handoff/feature-matrix.md
SOURCES-CHECK   every file has '## Sources'; URLs there match only: support.microsoft.com, learn.microsoft.com,
                ecma-international.org, iso.org, docs.oasis-open.org, help.libreoffice.org, wiki.documentfoundation.org
NO-CODE-CHECK   grep -rnE '^```[A-Za-z]' kb | grep -v '```text$'                                  -> empty
FUNCTION-CHECK  see plan.r1.json step S05 verification text
```

## Steps
Each step depends on the previous one (strict order; no parallel steps, because later files cite earlier IDs). Every step also runs STD-FILE-CHECK on the files it writes: front matter, ≤800 lines, Sources, no code fences, no stack wording.

| Step | Files | Action (summary) | Criteria |
| --- | --- | --- | --- |
| S00 | `WORKFLOW_HANDOFFS/office-suite-kb/sources-preflight.md` | Preflight: confirm the human approval grants H1 (direct web access) and H2 (jsonschema available); fetch on... | AC11 |
| S01 | `kb/01_scope-glossary.md` | Write scope, out-of-scope list (incl. every Cube, Web and Add-in/Automation function by name, tier OUT with... | AC1, AC3, AC5, AC6, AC7, AC8 |
| S02 | `kb/02_launcher-and-shell.md` | Write launcher (Grid/Page/Deck picker), recent files, settings, portable storage layout features (SHL-*). | AC1, AC3, AC5, AC6, AC7, AC8 |
| S03 | `kb/40_cross-cutting.md` | Write cross-cutting features (XCT-*): undo/redo, clipboard across apps, print + PDF export, autosave/crash ... | AC1, AC3, AC5, AC6, AC7, AC8 |
| S04 | `kb/10_grid/13_formula-engine.md` | Write formula engine features (GRD-FX-*): grammar, operators and precedence, A1/R1C1, relative/absolute/mix... | AC1, AC3, AC5, AC6, AC7, AC8 |
| S05 | `kb/10_grid/14_functions` | Write the math-trig function file(s) in kb/10_grid/14_functions/: math-trig.md, or math-trig-1.md, math-tri... | AC1, AC2, AC3, AC5, AC6, AC7, AC8 |
| S06 | `kb/10_grid/14_functions` | Write the statistical function file(s) in kb/10_grid/14_functions/: statistical.md, or statistical-1.md, st... | AC1, AC2, AC3, AC5, AC6, AC7, AC8 |
| S07 | `kb/10_grid/14_functions` | Write the logical function file(s) in kb/10_grid/14_functions/: logical.md, or logical-1.md, logical-2.md, ... | AC1, AC2, AC3, AC5, AC6, AC7, AC8 |
| S08 | `kb/10_grid/14_functions` | Write the text function file(s) in kb/10_grid/14_functions/: text.md, or text-1.md, text-2.md, ... when ove... | AC1, AC2, AC3, AC5, AC6, AC7, AC8 |
| S09 | `kb/10_grid/14_functions` | Write the date-time function file(s) in kb/10_grid/14_functions/: date-time.md, or date-time-1.md, date-tim... | AC1, AC2, AC3, AC5, AC6, AC7, AC8 |
| S10 | `kb/10_grid/14_functions` | Write the lookup-reference function file(s) in kb/10_grid/14_functions/: lookup-reference.md, or lookup-ref... | AC1, AC2, AC3, AC5, AC6, AC7, AC8 |
| S11 | `kb/10_grid/14_functions` | Write the financial function file(s) in kb/10_grid/14_functions/: financial.md, or financial-1.md, financia... | AC1, AC2, AC3, AC5, AC6, AC7, AC8 |
| S12 | `kb/10_grid/14_functions` | Write the information function file(s) in kb/10_grid/14_functions/: information.md, or information-1.md, in... | AC1, AC2, AC3, AC5, AC6, AC7, AC8 |
| S13 | `kb/10_grid/14_functions` | Write the engineering function file(s) in kb/10_grid/14_functions/: engineering.md, or engineering-1.md, en... | AC1, AC2, AC3, AC5, AC6, AC7, AC8 |
| S14 | `kb/10_grid/14_functions` | Write the database function file(s) in kb/10_grid/14_functions/: database.md, or database-1.md, database-2.... | AC1, AC2, AC3, AC5, AC6, AC7, AC8 |
| S15 | `kb/10_grid/14_functions` | Write the compatibility function file(s) in kb/10_grid/14_functions/: compatibility.md, or compatibility-1.... | AC1, AC2, AC3, AC5, AC6, AC7, AC8 |
| S16 | `kb/10_grid/14_functions/dynamic-array-and-lambda.md` | Write the dynamic-array-and-lambda cross-reference file: function_count 0, category_total 0 with explanatio... | AC1, AC2, AC3, AC5, AC6, AC7, AC8 |
| S17 | `kb/10_grid/11_cell-model-data-entry.md` | Write kb/10_grid/11_cell-model-data-entry.md: value types, data entry, autofill, fill series, number format... | AC1, AC3, AC5, AC6, AC7, AC8 |
| S18 | `kb/10_grid/12_formatting.md` | Write kb/10_grid/12_formatting.md: cell/row/column formatting, styles, conditional formatting (GRD-FMT-*). | AC1, AC3, AC5, AC6, AC7, AC8 |
| S19 | `kb/10_grid/15_data-tools.md` | Write kb/10_grid/15_data-tools.md: sort, autofilter, tables, data validation, find/replace, remove duplicat... | AC1, AC3, AC5, AC6, AC7, AC8 |
| S20 | `kb/10_grid/16_charts.md` | Write kb/10_grid/16_charts.md: chart types, elements, data binding, sparklines (GRD-CHT-*). | AC1, AC3, AC5, AC6, AC7, AC8 |
| S21 | `kb/10_grid/18_file-io.md` | Write kb/10_grid/18_file-io.md: .xlsx/.csv/.ods read/write, preserved vs dropped content (GRD-IO-*). | AC1, AC3, AC5, AC6, AC7, AC8 |
| S22 | `kb/10_grid/10_ui-layout.md` | Write Grid UI layout (GRD-UI-*): ribbon tabs/groups, formula bar, name box, sheet tabs, status bar, panes, ... | AC1, AC3, AC5, AC6, AC7, AC8, AC10 |
| S23 | `kb/10_grid/17_shortcuts.md` | Write Grid keyboard shortcuts (GRD-KEY-*), each mapped to the feature ID it triggers; platform variants (Wi... | AC1, AC3, AC5, AC6, AC7, AC8 |
| S24 | `kb/20_page/201_text-and-paragraph.md` | Write kb/20_page/201_text-and-paragraph.md: features PAG-TXT. | AC1, AC3, AC5, AC6, AC7, AC8 |
| S25 | `kb/20_page/202_styles.md` | Write kb/20_page/202_styles.md: features PAG-STY. | AC1, AC3, AC5, AC6, AC7, AC8 |
| S26 | `kb/20_page/203_page-layout-sections.md` | Write kb/20_page/203_page-layout-sections.md: features PAG-LAY. | AC1, AC3, AC5, AC6, AC7, AC8 |
| S27 | `kb/20_page/204_tables.md` | Write kb/20_page/204_tables.md: features PAG-TBL. | AC1, AC3, AC5, AC6, AC7, AC8 |
| S28 | `kb/20_page/205_images-shapes.md` | Write kb/20_page/205_images-shapes.md: features PAG-IMG. | AC1, AC3, AC5, AC6, AC7, AC8 |
| S29 | `kb/20_page/206_lists.md` | Write kb/20_page/206_lists.md: features PAG-LST. | AC1, AC3, AC5, AC6, AC7, AC8 |
| S30 | `kb/20_page/207_references.md` | Write kb/20_page/207_references.md: features PAG-REF (TOC, footnotes, captions, fields). | AC1, AC3, AC5, AC6, AC7, AC8 |
| S31 | `kb/20_page/208_review.md` | Write kb/20_page/208_review.md: features PAG-REV (comments, track changes). | AC1, AC3, AC5, AC6, AC7, AC8 |
| S32 | `kb/20_page/210_file-io.md` | Write kb/20_page/210_file-io.md: features PAG-IO (.docx/.odt/.rtf/.txt read-write, .pdf export). | AC1, AC3, AC5, AC6, AC7, AC8 |
| S33 | `kb/20_page/200_ui-layout.md` | Write kb/20_page/200_ui-layout.md: features PAG-UI with ASCII wireframes for Main window, Ribbon, Paragraph... | AC1, AC3, AC5, AC6, AC7, AC8, AC10 |
| S34 | `kb/20_page/209_shortcuts.md` | Write kb/20_page/209_shortcuts.md: features PAG-KEY mapped to feature IDs. | AC1, AC3, AC5, AC6, AC7, AC8 |
| S35 | `kb/30_deck/301_slides-and-layouts.md` | Write kb/30_deck/301_slides-and-layouts.md: features DCK-SLD. | AC1, AC3, AC5, AC6, AC7, AC8 |
| S36 | `kb/30_deck/302_masters-themes.md` | Write kb/30_deck/302_masters-themes.md: features DCK-MST. | AC1, AC3, AC5, AC6, AC7, AC8 |
| S37 | `kb/30_deck/303_text-shapes-images.md` | Write kb/30_deck/303_text-shapes-images.md: features DCK-OBJ. | AC1, AC3, AC5, AC6, AC7, AC8 |
| S38 | `kb/30_deck/304_tables-charts.md` | Write kb/30_deck/304_tables-charts.md: features DCK-TBC. | AC1, AC3, AC5, AC6, AC7, AC8 |
| S39 | `kb/30_deck/305_transitions-animations.md` | Write kb/30_deck/305_transitions-animations.md: features DCK-ANI. | AC1, AC3, AC5, AC6, AC7, AC8 |
| S40 | `kb/30_deck/306_slideshow-presenter-view.md` | Write kb/30_deck/306_slideshow-presenter-view.md: features DCK-SHW. | AC1, AC3, AC5, AC6, AC7, AC8 |
| S41 | `kb/30_deck/308_file-io.md` | Write kb/30_deck/308_file-io.md: features DCK-IO (.pptx/.odp read-write, .pdf export). | AC1, AC3, AC5, AC6, AC7, AC8 |
| S42 | `kb/30_deck/300_ui-layout.md` | Write kb/30_deck/300_ui-layout.md: features DCK-UI with ASCII wireframes for Main window, Ribbon, Slide sor... | AC1, AC3, AC5, AC6, AC7, AC8, AC10 |
| S43 | `kb/30_deck/307_shortcuts.md` | Write kb/30_deck/307_shortcuts.md: features DCK-KEY mapped to feature IDs. | AC1, AC3, AC5, AC6, AC7, AC8 |
| S44 | `kb/90_handoff/open-questions.md` | Write open questions OQ-NNN: the 8 mandatory topics plus every decision deferred by earlier files (grep 'se... | AC1, AC6, AC7, AC8, AC9 |
| S45 | `kb/90_handoff/feature-matrix.md` | Write the single feature matrix table `/ ID / Name / App / Tier / Depends on / File /`, one row per feature... | AC3, AC4, AC7, AC8 |
| S46 | `kb/00_INDEX.md` | Write the master index: link to every kb file with one-line purpose, every feature ID grouped by file, tier... | AC1, AC7, AC8 |
| S47 | `kb`, `WORKFLOW_HANDOFFS/office-suite-kb` | Reconcile: run every Global check in PLAN.md over the whole kb/; fix only cross-file inconsistencies the ch... | AC1, AC2, AC3, AC4, AC5, AC6, AC7, AC8, AC9, AC10, AC11 |

## Acceptance criteria

- **AC1**: Every file in the kb/ tree (per PLAN.md § Output tree) exists with valid YAML front matter (id, title, app, tiers_present, related_files, sources_count); 00_INDEX.md links every file and lists every feature ID.  
  Check: Run TREE-CHECK and INDEX-CHECK from PLAN.md § Global checks. → TREE-CHECK prints no missing file; INDEX-CHECK prints no unlisted ID or unlinked file.
- **AC2**: Each function category file (or its parts) covers every function in the official Microsoft category list and states the official count in its header.  
  Check: Run FUNCTION-CHECK on every file in kb/10_grid/14_functions/ and compare category_total to the official list URL cited in each header. → Every heading count equals function_count; per-category sums equal category_total equals official count.
- **AC3**: Every feature and function has a tier (MVP, V1, V2, OUT with reason) and no MVP item depends on a non-MVP item.  
  Check: Run TIER-CHECK and MVP-CLOSURE-CHECK from PLAN.md § Global checks. → TIER-CHECK counts match; MVP-CLOSURE-CHECK prints nothing.
- **AC4**: kb/90_handoff/feature-matrix.md has exactly one row per feature ID defined across all kb files.  
  Check: Run MATRIX-COUNT-CHECK from PLAN.md § Global checks. → The two counts printed are equal and the diff of ID sets is empty.
- **AC5**: No verbatim copying of source documentation; every unverified claim is tagged [UNVERIFIED].  
  Check: [REQUIRES HUMAN REVIEW] Executor spot-checks at least 5 entries per file against their cited source and confirms paraphrase; human reviewer samples the result. `grep -rn '\[UNVERIFIED\]' kb` lists the tagged claims. → No sampled sentence is a verbatim copy; unverified claims are tagged and listed in the final reply.
- **AC6**: kb/ contains no application code, no stack choice, and no silently resolved open decision.  
  Check: Run NO-CODE-CHECK from PLAN.md § Global checks and confirm every decision in open-questions.md is phrased as an open question with options, not a choice. → NO-CODE-CHECK prints nothing; open-questions.md entries each list options and an owner, with status OPEN.
- **AC7**: Every kb file ends with a ## Sources section listing URLs from the authorised domains; sources_count matches.  
  Check: Run SOURCES-CHECK from PLAN.md § Global checks. → No file missing Sources; no URL outside the authorised domain list; counts match.
- **AC8**: Every kb file is at most 800 lines and every entry follows the prompt's feature or function schema.  
  Check: Run `find kb -name '*.md' -exec wc -l {} + | awk '$2!="total" && $1>800'` plus the FEATURE-CHECK/FUNCTION-CHECK field counts. → No file over 800 lines; all field counts equal entry counts.
- **AC9**: kb/90_handoff/open-questions.md contains at least: target stack, formula engine strategy (in-house vs library, license compatibility), OOXML fidelity target, rendering engine for documents/slides, portable-mode storage location, localized function names, licensing of bundled fonts, final UI language.  
  Check: `grep -ciE '^### OQ-[0-9]{3} — ' kb/90_handoff/open-questions.md` and grep each mandatory topic keyword (stack, formula engine, fidelity, rendering, portable, locali[sz]ed function, font licens, UI language). → >= 8 OQ entries; every mandatory keyword found.
- **AC10**: Each app's ui-layout file has a textual description plus ASCII wireframes of the main window, ribbon tab structure and required dialogs/panes, with MVP elements marked.  
  Check: `grep -cE '^#### Wireframe: ' <ui-layout file>` and grep the required wireframe titles (Grid: Main window, Ribbon, Format Cells, Insert Function, Conditional Formatting manager; Page: Main window, Ribbon, Paragraph, Styles pane; Deck: Main window, Ribbon, Slide sorter, Presenter view); `grep -c '\[MVP\]'` > 0. → All required wireframe titles present in ```text blocks; MVP markers present.
- **AC11**: Web access to the authoritative sources is verified before any kb file is written, and the final reply follows the prompt's Expected response format.  
  Check: S00 records HTTP reachability of each source domain in sources-preflight.md; S47 final reply contains only: file tree with line counts, coverage table, [UNVERIFIED] list, pointer to open-questions.md. → All source domains reachable (else BLOCKED and stop); final reply has exactly the 4 required parts.

## Risks and Open Questions (human decision required at approval)
- **H1: Web access.** Do you authorize the Executor to run web search and fetch directly against the authoritative domains? The template default is a separate, user-invoked MCP Agent for each lookup, which is impractical for more than 450 functions.
- **H2: Validator runtime.** `jsonschema` is missing (THINK E3), so the Executor preflight is BLOCKED. Do you authorize `python3 -m pip install --user "jsonschema>=4.23.0"`, or a venv you choose?
- **H3: Session cadence.** The template default is one step per fresh session (48 sessions). Do you instead authorize the Executor to continue to the next step in the same session after each PASS, writing a report per step and stopping at FAIL, BLOCKED or about 50% context?
- **H4: Naming and structure assumptions.** Do you accept THINK §3B (function-file parts), §3C (dynamic-array-and-lambda as a cross-reference file), §3D (Cube, Web and Add-in functions listed OUT in 01_scope-glossary) and §3E (200_/300_ prefixes)?
- **Risk: official counts change.** Microsoft adds functions over time. Each count is pinned to its list URL and retrieval date in the file header.
- **Risk: some Microsoft pages may block automated fetching.** In that case S00 fails BLOCKED. It does not fall back to writing from memory (prompt Assumption 4).

## Out of Scope
- Application code, prototypes, scripts committed to kb/, stack or library choice, UI artwork, translations of the KB, and changes to template files.

## Verification Checkpoint
- After each step: that step's verification (STD-FILE-CHECK plus FEATURE-CHECK or FUNCTION-CHECK), then a report at `WORKFLOW_HANDOFFS/office-suite-kb/report.<step>.r1.json` validated with `validate_handoff.py --check-files`.
- After S47: AC1-AC11, each marked PASS, FAIL or BLOCKED with evidence. AC5 additionally needs a human sample review.

## Human Approval
PENDING. To approve, reply with an explicit statement naming **plan r1** and your answers to H1-H4. The Planner will then create `plan.r1.approved.json` recording your exact words. Any change to H4 or to the steps creates revision r2 instead.

