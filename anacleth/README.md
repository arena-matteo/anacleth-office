# Anacleth Office

Portable office suite with three apps: **Anacleth Scribe** (documents), **Anacleth Table**
(spreadsheets) and **Anacleth Slide** (presentations). Double-click the program to open the
launcher, then pick an app. Every document opens in its own process.

The specification lives in `../kb/` (start at `kb/00_INDEX.md`); decisions are in
`kb/90_handoff/open-questions.md`.

## Milestone status

Milestone 1 (done): Tauri project, launcher, data folder chosen by the user (remembered by
`anacleth-data.txt` next to the program), Italian/English settings, the three editor windows
with the paper and watercolor theme. Editing features arrive in later milestones.

Diagnostic log (done): one file per day in `<data folder>/logs/` shared by all processes,
interface errors and core panics included; level, retention and "Open log folder" in
Settings (KB XCT-LOG-001/002).

Milestone 2a/2b (done): in-house calculation engine for Table (`src-tauri/src/engine/`):
values, A1 references, formula parser with the reference precedence, coercion, dependency
graph with incremental recalculation and circular-reference detection, 42 functions; grid
editing in the Table window. Formulas use the invariant grammar (`.` decimals, `,`
separators) for now; locale-aware entry comes with number formats.

Milestone 2c (done): Table files (`src-tauri/src/files/`, `src-tauri/src/table.rs`).
New/Open/Save/Save As from the File tab and Ctrl+N/O/S, Ctrl+Shift+S/F12; `.xlsx` read and
write (first sheet, values and formulas, shared formulas expanded, `_xlfn.` prefixes),
checked both ways with LibreOffice; CSV with UTF-8/Windows-1252 detection and separator
detection (the user is asked when ambiguous). Files with content this version drops open
with a warning, and saving over them asks first (Save As suggested). Safe save: temporary
file then rename, or a protected copy then overwrite. Optional backup of the previous
version in `<data folder>/backup/`. Recent files (10 by default) in the launcher and the
File tab; author from Settings or the account name, with a one-time notice; closing with
unsaved changes asks Save / Don't save / Cancel.

Milestone 3 (done): regional format and number formats. `engine/locale.rs`: Italian and
English (US) regional formats (setting, default from the language): numbers, dates and
formulas typed and shown in the locale (`=ROUND(A1*1,22;2)`), stored invariant in files;
recognition of percentages, currency, thousands, dates and times on entry, with the
matching format. `engine/numfmt.rs`: the reference's format codes (sections, conditions,
colors, placeholders, scaling, percent, scientific, literals, currency tags, dates, times,
elapsed time, fractions of a second). Formats kept in `.xlsx` (built-in ids and custom
codes), checked with LibreOffice in both locales. New functions DATE, TIME, TODAY, NOW,
YEAR, MONTH, DAY, HOUR, MINUTE, SECOND, WEEKDAY, TEXT; formulas inherit the format of their
first reference. Interface: Number group in the Home tab, Ctrl+1 custom format and the
reference's Ctrl+Shift shortcuts, range selection (drag, Shift+arrows, Shift+click),
Delete on a range, average/count/sum in the status bar.

Next: milestone 4 — cell formatting (font, fill, borders, alignment), column widths and row
heights, copy/paste and undo/redo.

## Documentation

User guide, written locally for now and published later with this README:
`docs/it/guida.md` (Italian) and `docs/en/guide.md` (English).

## Build

Requirements: Rust (stable), Node.js 18+, and on Linux the WebKitGTK 4.1 development
packages.

    npm install
    npm run dev        # run from source
    npm run build      # release build and Linux AppImage
    cd src-tauri && cargo test

Windows and macOS packages must be built on those systems (`npm run build`, after adding
the matching bundle targets in `src-tauri/tauri.conf.json`).

## Layout

- `src/` — interface (HTML, CSS, JavaScript modules, no framework)
- `src-tauri/` — Rust core: modes, portable data folder, settings, process launching,
  calculation engine (`engine/`), file formats (`files/`)
- `docs/` — user guide (Italian and English)
- `design/` — source artwork (app icon)
