# THINK: Office-suite functional knowledge base (task `office-suite-kb`)

Decision record for `plan.r1.json`. Contains no source code. Status: **pending human approval**.

## 1. Evidence

| ID | Evidence | Source |
| --- | --- | --- |
| E1 | The user supplied a complete, reviewed prompt (Objective, Context, Requirements 1-9, Assumptions, Acceptance criteria, Expected response format). It enters the workflow directly at the Planner stage. | `SOURCE_PROMPT.md` |
| E2 | The workspace holds only the workflow template (agents/, instructions/, skills/, README.md). No `kb/` and no application code exist yet. | `ls` of the workspace root, 2026-11-16 |
| E3 | The handoff validator needs Python >=3.11 and `jsonschema` >=4.23.0. Python 3.15.2 is present, but `jsonschema` is **not installed**, so `validate_handoff.py` exits 2 (BLOCKED). | Local `python3 -c "import jsonschema"` → ModuleNotFoundError |
| E4 | The template routes external data through a user-invoked MCP Agent. The prompt needs web research on almost every step and says to stop rather than write from memory if web access is unavailable. | `instructions/mcp-integration.instructions.md`; SOURCE_PROMPT Assumptions |
| E5 | The validator refuses execution while `context.blocking_unknowns` is non-empty and requires a human-approved plan snapshot. | `validate_handoff.py` `main()` |
| E6 | The Executor works one step per invocation and stops after each PASS, so the next step needs a fresh, user-mediated session. | `agents/executor.agent.md`, `skills/agent-workflow/SKILL.md` |

## 2. Task class

**Substantial.** The task has about 45 output files, three apps, more than 450 spreadsheet functions to verify one by one against external sources, and cross-file invariants (unique IDs, MVP dependency closure, matrix row count). It cannot be done or checked as a single operation.

## 3. Options considered

### A. Decomposition granularity
1. **One step per output file, ordered by dependency (chosen).** Each step's check is narrow and deterministic (front matter, line count, ID uniqueness, function count against the official list). A failure stays contained in one file.
2. One step per app (Grid / Page / Deck). Fewer sessions, but each step would far exceed the 60% context budget because of the web research, and a failure would hide inside a large batch.
3. One step for everything. Rejected: this cannot be verified step by step and breaks the template's atomic-step rule.

### B. Function files that exceed ~800 lines
Estimated sizes, at about 14-16 lines per 13-field block: Statistical (~110 functions) ≈ 1,700 lines, Math & Trig (~80) ≈ 1,250, and Financial, Engineering and Text are near or above 800.
- **Chosen:** split into numbered parts (`statistical-1.md`, `statistical-2.md`, …) in alphabetical order. Each part's front matter carries `function_count` (that part) and `category_total` (the official count). A category that fits in one file keeps the plain name (`logical.md`).
- Rejected: compressing entries into one table row each. That makes 13 fields unreadable for the downstream agents.

### C. `dynamic-array-and-lambda`, which is not an official Microsoft category
Microsoft files the dynamic-array functions (FILTER, SORT, UNIQUE, SEQUENCE, …) under Lookup & Reference and Math & Trig, and the LAMBDA family (LAMBDA, LET, MAP, REDUCE, SCAN, BYROW, BYCOL, MAKEARRAY, ISOMITTED) under Logical. [ASSUMPTION: to be confirmed in S00 research]
- **Chosen:** each function's canonical entry stays in its official category, so official counts match. `dynamic-array-and-lambda.md` is a cross-reference file. It lists those functions by name and canonical file, and documents shared spill and lambda semantics with references to `13_formula-engine.md` IDs. It holds no duplicate entries, so its `function_count` is 0 and its header says this.
- Rejected: moving the entries into this file. That breaks the "count matches the official category list" criterion for three other files.

### D. Official categories not in the prompt's list
Microsoft's function reference also has Cube, Web, and Add-in & Automation categories. All of these are OUT by Requirement 6.
- **Chosen:** do not create a file for them. Each function is listed by name with tier OUT and a reason in `01_scope-glossary.md` § Out of scope, so no function silently disappears. Partly-network functions in other categories (IMAGE, for example) keep their entry in their official file, and the URL behavior is tiered OUT.

### E. File naming inside `20_page/` and `30_deck/`
The prompt says "same pattern" but gives no numbers. Page has 11 files, which overflows a 20-29 two-digit range.
- **Chosen:** three-digit prefixes. Page uses `200_`…`210_` and Deck uses `300_`…`308_`, keeping the prompt's file order. Grid keeps the prompt's exact names. [ASSUMPTION; reversible by renaming before S45 and S46]

### F. Entry layout (machine-readable)
- Features use one Markdown block each: heading `### <ID> — <Name>`, then a fixed field list in the prompt's order (User task, Behavior, UI location, Inputs/outputs, Edge cases, OOXML mapping, Tier, Depends on).
- Functions use heading `### <FUNCTION NAME>`, then the 13 fields in the prompt's order.
- Headings make counting deterministic with `grep`.

### G. ID scheme
`<APP>-<AREA>-<NNN>`. APP is one of SHL (launcher/shell), XCT (cross-cutting), GRD, PAG and DCK. AREA codes are defined once in `01_scope-glossary.md`, for example GRD-FMT, PAG-REV and DCK-ANI. Numbers are never reused.

## 4. Chosen approach

48 dependency-ordered steps (S00-S47), one output file or file group per step, in this order:

1. Preflight (S00)
2. Global definitions (S01-S03)
3. Grid formula engine and functions (S04-S16)
4. Grid features, then Grid UI and shortcuts (S17-S23)
5. Page (S24-S34)
6. Deck (S35-S43)
7. Handoff files (S44-S45)
8. Index (S46)
9. Whole-tree reconciliation (S47)

UI-layout and shortcut files come **after** the feature files of their app, so they can cite real IDs and tiers. The feature matrix and index come last. Reconciliation (S47) is the only step allowed to touch any `kb/` file, and only to fix cross-file inconsistencies that its checks find.

## 5. Constraints and invariants
- No application code and no stack choice. Fenced blocks inside `kb/` are allowed only as ```` ```text ```` for ASCII wireframes and grammar sketches.
- Only authoritative sources: Microsoft Support/Learn, ECMA-376 / ISO/IEC 29500, OASIS OpenFormula, and LibreOffice Help as a cross-check. Anything not verified is tagged `[UNVERIFIED]`.
- Descriptions are written functionally in the KB's own words, with no copied prose or artwork.
- Open decisions go into `90_handoff/open-questions.md` and are never resolved inside the KB.
- Every file has YAML front matter (`id`, `title`, `app`, `tiers_present`, `related_files`, `sources_count`), at most 800 lines, and ends with `## Sources`.

## 6. Blast radius
Writes are limited to the new directory `kb/` and the task folder `WORKFLOW_HANDOFFS/office-suite-kb/`. No existing file is modified. Network use is read-only fetching of public documentation. Nothing is sent to external services beyond ordinary page requests and search queries about Office features.

## 7. Open questions requiring a human decision before S00
- **H1: Web access.** Do you authorize the Executor to use web search and fetch directly on the listed authoritative domains, instead of a separately invoked MCP Agent for every lookup? Without this, every step needs manual MCP round-trips.
- **H2: Validator runtime.** Do you authorize installing `jsonschema>=4.23.0`, for example `python3 -m pip install --user "jsonschema>=4.23.0"` or a venv? Without it, the Executor preflight is BLOCKED by template rule.
- **H3: Session cadence.** The template requires one step per fresh session, which means 48 sessions. Do you instead authorize the Executor to run consecutive steps in one session, writing a report per step and stopping on any FAIL or BLOCKED or near 50% context?
- **H4: Naming assumptions.** Do you accept decisions B, C, D and E above?
