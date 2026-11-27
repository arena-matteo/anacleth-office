# S00 Preflight: approvals and source reachability

Task `office-suite-kb`, plan `plan.r1.approved.json` (revision 1). Executed 2026-11-16 (UTC).

## Approval evidence
- The user's statement in the Claude Code chat session replying to the plan r1 handoff: "H1: si - H2: si - H3: si - H4: si".
- H1 grants direct web access. H2 grants the validator runtime. H3 allows consecutive steps in one session. H4 accepts THINK §3B-§3E.
- Recorded in `plan.r1.approved.json` › `approval.evidence`.

## Validator runtime (H2)
- `pip` is not available for the system Python 3.15.2, so `pip install --user` was not possible.
- A venv was created at `WORKFLOW_HANDOFFS/office-suite-kb/.venv` and `jsonschema>=4.23.0` was installed into it.
- Validator preflight output:

```text
$ WORKFLOW_HANDOFFS/office-suite-kb/.venv/bin/python skills/agent-workflow/validate_handoff.py WORKFLOW_HANDOFFS/office-suite-kb/plan.r1.approved.json --check-files --require-approved-plan
PASS: structure and references valid; human approval authenticity must be checked separately.
task_id=office-suite-kb handoff_id=office-suite-kb.plan.r1.approved revision=1
sha256=6a5f01966022a02c56d8263eaf5514a7d5de94c3d8196776af73c9457aeb9f15
```

## Source reachability (H1)

| Source | URL probed | UTC | Result |
| --- | --- | --- | --- |
| Microsoft Support (Excel function list) | https://support.microsoft.com/en-us/office/excel-functions-by-category-5f91f4e9-7b42-46d2-9bd1-63f26a86c0eb | 2026-11-16T10:15Z | HTTP 200, 200 KB |
| Microsoft Learn (Open Specifications) | https://learn.microsoft.com/en-us/openspecs/office_standards/ms-oi29500/1fd4a662-8623-49c0-82f0-18fa91b413b8 | 2026-11-16T10:15Z | HTTP 200, 67 KB |
| Ecma International (ECMA-376) | https://ecma-international.org/publications-and-standards/standards/ecma-376/ | 2026-11-16T10:15Z | HTTP 200, 88 KB |
| OASIS (OpenFormula, ODF 1.3 Part 4) | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | 2026-11-16T10:15Z | HTTP 200, 1.8 MB |
| LibreOffice Help | https://help.libreoffice.org/latest/en-US/text/scalc/01/04060100.html | 2026-11-16T10:15Z | HTTP 200, 11 KB |

All five source domains are reachable.

## Operational notes for later steps
- support.microsoft.com rate-limits parallel requests and answers with a short "The request is blocked" page. The fetcher runs serially with a 1.5 s delay, treats any response under 20 KB as blocked, and retries. Blocked responses are never used as evidence.
- Function reference pages resolve under `https://support.microsoft.com/en-us/excel/functions/<slug>`, the canonical base of the by-category page.
- The official list (by-category page, parsed 2026-11-16) has these function counts per category, excluding each table's header row:

| Category | Count |
| --- | --- |
| Compatibility | 41 |
| Cube | 7 |
| Database | 12 |
| Date and time | 25 |
| Engineering | 54 |
| Financial | 55 |
| Information | 22 |
| Logical | 19 |
| Lookup and reference | 40 |
| Math and trigonometry | 83 |
| Statistical | 111 |
| Text | 42 |
| User-defined (add-ins) | 3 |
| Web | 3 |

- LibreOffice is installed locally (`/usr/bin/soffice`). It is used headless only to recompute example results as a cross-check. It is not a source of record.

## Result
**PASS.** The approvals are present, the validator gives PASS, and all sources are reachable.
