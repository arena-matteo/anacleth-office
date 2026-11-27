---
id: SHL
title: Launcher, recent files, settings, portable storage and window management
app: shell
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/01_scope-glossary.md, kb/40_cross-cutting.md, kb/90_handoff/open-questions.md]
sources_count: 6
---

# Launcher, recent files, settings, portable storage and window management

The shell is the part of the product that exists before and around the three editors. Reference behavior is the Microsoft 365 start screen, the File › Open recent list and the File › Options dialog. These are adapted to a single executable that hosts Grid, Page and Deck and never touches the network.

**Planner note:** one executable hosting three editors implies either one process with three document types or a launcher that spawns editor processes. The choice affects SHL-WIN-004 (single instance) and clipboard sharing (XCT-CLP-003). See OQ list.

## Wireframe: Launcher [MVP]

```text
+--------------------------------------------------------------------------+
| <Product>                                               [Settings] [?]   |
+--------------------------------------------------------------------------+
|  New                                                                     |
|  +-----------------+  +-----------------+  +-----------------+           |
|  |   [ Grid ]      |  |   [ Page ]      |  |   [ Deck ]      |  [MVP]    |
|  | Blank workbook  |  | Blank document  |  | Blank deck      |           |
|  +-----------------+  +-----------------+  +-----------------+           |
|  Templates (local folder) ...                                  [V2]      |
|                                                                          |
|  [Open...]                                                     [MVP]     |
|                                                                          |
|  Recent                           [ Recent | Pinned ]          [MVP/V1]  |
|  | icon | name.xlsx      | folder path            | 2026-11-16 | (pin)  |
|  | icon | report.docx    | folder path            | yesterday  | (pin)  |
|  | icon | pitch.pptx     | (missing) folder path  | last week  |        |
+--------------------------------------------------------------------------+
| Data folder: <path>  (portable)                                          |
+--------------------------------------------------------------------------+
```

## Launcher

### SHL-LCH-001 — Launcher window
- **User task:** Choose which kind of document to work on when the program starts.
- **Behavior:** On start with no file argument, the program shows the launcher. It has three create tiles (Grid, Page, Deck), an Open command and the recent-files list (SHL-REC-001). Choosing a tile opens a new editor window with a blank document of that type. The launcher stays reachable from every editor through File › New / Open and the Window menu.
- **UI location:** Program start; File › New in each editor.
- **Inputs/outputs:** Input: user choice. Output: a new editor window.
- **Edge cases:** If the data folder is not writable at start, show a warning and continue with recent files and settings disabled (SHL-PRT-002). Keyboard-only users can reach every tile (XCT-ACC-001).
- **OOXML mapping:** none (application state)
- **Tier:** MVP
- **Depends on:** SHL-PRT-001, XCT-ACC-001

### SHL-LCH-002 — Create blank document
- **User task:** Start a new, empty workbook, document or presentation.
- **Behavior:** Creates an untitled in-memory document. Grid gets one sheet by default, or the count from SHL-SET-005. Page gets one empty paragraph in the default style. Deck gets one title slide from the default theme. The window title shows a generated name (for example "Workbook1") until the first save.
- **UI location:** Launcher tiles; File › New › Blank in each editor; Ctrl+N inside an editor creates a document of the same type (GRD-KEY, PAG-KEY, DCK-KEY entries).
- **Inputs/outputs:** Output: an untitled document.
- **Edge cases:** Untitled documents count as unsaved (SHL-WIN-003). Generated names increase per type during the session and never collide with open documents.
- **OOXML mapping:** none until saved
- **Tier:** MVP
- **Depends on:** SHL-LCH-001

### SHL-LCH-003 — Open existing file
- **User task:** Open a file from disk.
- **Behavior:** Shows the operating system's file-open dialog, filtered to supported extensions with an "All supported files" default. The editor is chosen by file type (.xlsx/.csv/.ods → Grid, .docx/.odt/.rtf/.txt → Page, .pptx/.odp → Deck). If the file is already open, its window is focused instead of opening a second copy.
- **UI location:** Launcher › Open; File › Open in every editor (Ctrl+O).
- **Inputs/outputs:** Input: file path. Output: an editor window with the loaded document, and an entry in the recent list.
- **Edge cases:** Unsupported or corrupt file → error message naming the file and reason, nothing opened. Read-only file → opens with a read-only indicator; Save redirects to Save As. File locked by another process → offer to open read-only. Formats not listed in the file-io files → refused.
- **OOXML mapping:** Package entry point `[Content_Types].xml` and `_rels/.rels` decide the document type (GRD-IO, PAG-IO, DCK-IO entries).
- **Tier:** MVP
- **Depends on:** SHL-LCH-001

### SHL-LCH-004 — Open from command line / file association
- **User task:** Double-click a file in the OS file manager, or pass a path when launching, to open it directly.
- **Behavior:** If the executable receives one or more file paths as arguments, it opens each one in the right editor and skips the launcher. Because the product has no installer, it does not register file associations by itself. An optional, user-triggered "Register file associations" action in Settings may be offered (see OQ list).
- **UI location:** Command-line arguments; Settings › General › File associations (optional).
- **Inputs/outputs:** Input: paths. Output: editor windows.
- **Edge cases:** A non-existent path produces an error dialog listing it, and the other paths still open. On macOS, file-open events arrive through the OS application events and not as arguments [UNVERIFIED].
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** SHL-LCH-003

### SHL-LCH-005 — Drag and drop to open
- **User task:** Open a file by dropping it on the launcher or an editor window.
- **Behavior:** Dropping a supported file on the launcher opens it as in SHL-LCH-003. Dropping it on an editor's title or tab area opens it in a new window. Dropping into the document body inserts content where the editor supports insertion (for example an image into Page or Deck). Otherwise it opens the file.
- **UI location:** Launcher window, editor windows.
- **Inputs/outputs:** Input: dropped file list.
- **Edge cases:** Multiple files → each opens. Mixed supported and unsupported files → the unsupported ones are reported in one message.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** SHL-LCH-003

### SHL-LCH-006 — Skip the launcher on start
- **User task:** Start straight into a blank document of a preferred type.
- **Behavior:** A setting, "Show launcher when the program starts" (on by default), can be turned off. When it is off, start-up without arguments opens a blank document of the app chosen in "Default editor at start-up". This matches the reference option that bypasses the start screen.
- **UI location:** Settings › General › Start-up.
- **Inputs/outputs:** Setting values stored in the settings file (SHL-PRT-004).
- **Edge cases:** File arguments always override the setting.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** SHL-SET-001, SHL-LCH-002

### SHL-LCH-007 — Local templates
- **User task:** Start a document from a template stored on disk.
- **Behavior:** The launcher lists template files (.xltx/.dotx/.potx and ODF templates) from a `templates` folder inside the data folder and from a user-chosen extra folder. Opening a template creates an untitled document with the template's content. The template file is never modified.
- **UI location:** Launcher › Templates; File › New in each editor.
- **Inputs/outputs:** Input: template file. Output: untitled document.
- **Edge cases:** Macro-enabled templates (.xltm/.dotm/.potm) load without their macro parts (see `kb/01_scope-glossary.md` §2). An empty folder shows a hint, not an error. No online template gallery exists.
- **OOXML mapping:** Template content type in `[Content_Types].xml` (for example the `...template.main+xml` variants); saved documents use the non-template content type.
- **Tier:** V2
- **Depends on:** SHL-LCH-002, SHL-PRT-001

## Recent files

### SHL-REC-001 — Recent files list
- **User task:** Reopen a file used recently without browsing for it.
- **Behavior:** Every successful open or save adds the file's absolute path to the top of a most-recently-used list shared by all three editors. Each row shows type icon, file name, folder and last-opened date. Each editor's File › Open view shows the same list filtered to its own type. Selecting a row opens the file.
- **UI location:** Launcher › Recent; File › Open › Recent in each editor.
- **Inputs/outputs:** Stored in the data folder (SHL-PRT-001) as a list of {path, type, last_opened, pinned}.
- **Edge cases:** Paths on removable drives are stored as found. How entries on a portable drive whose drive letter changes are resolved is an open product decision (see OQ list). Duplicate entries for the same file are merged. The maximum length comes from SHL-REC-004.
- **OOXML mapping:** none (application state)
- **Tier:** MVP
- **Depends on:** SHL-PRT-001, SHL-LCH-003

### SHL-REC-002 — Pinned (favorite) files
- **User task:** Keep important files at the top of the list permanently.
- **Behavior:** Users can pin or unpin a recent entry through a pin toggle or the context menu. Pinned entries appear in a separate "Pinned" view and are never pushed out by new entries. This mirrors the reference's move from in-list pins to a separate Favorites list.
- **UI location:** Launcher › Recent row › pin icon; row context menu › Pin / Unpin.
- **Inputs/outputs:** The `pinned` flag in the recent-files store.
- **Edge cases:** Removing an entry from the list removes it from both views. Pinned entries do not count against the recent-list limit.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** SHL-REC-001

### SHL-REC-003 — Remove entries and clear the list
- **User task:** Clean up the recent list.
- **Behavior:** The row context menu offers "Remove from list" (removes the entry only, never the file) and "Clear unpinned items" (removes all unpinned entries after confirmation). No command in the list deletes files from disk.
- **UI location:** Launcher › Recent › row context menu.
- **Inputs/outputs:** Updates the recent-files store.
- **Edge cases:** Clear asks for confirmation. The action cannot be undone.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** SHL-REC-001

### SHL-REC-004 — Recent list length and privacy
- **User task:** Control how many recent files are remembered, or switch the list off.
- **Behavior:** The setting "Number of recent documents to show" is an integer. Setting it to 0 hides the list and stops recording, matching the reference behavior. When the setting goes back above 0, only files opened from then on appear.
- **UI location:** Settings › General › Recent files.
- **Inputs/outputs:** Integer setting (default value is an open product choice; see OQ list).
- **Edge cases:** Reducing the number trims the oldest unpinned entries immediately.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** SHL-REC-001, SHL-SET-001

### SHL-REC-005 — Missing file handling
- **User task:** Understand why a recent entry does not open.
- **Behavior:** Before opening an entry, the shell checks that the file exists. If it does not, the row shows a "not found" state and the user can remove the entry or browse for the file. A file moved outside the program has a stale link until it is opened again from its new location, which then adds a fresh entry.
- **UI location:** Launcher › Recent; File › Open › Recent.
- **Inputs/outputs:** File-system existence check.
- **Edge cases:** A drive that is temporarily unavailable is shown as "not available", not removed automatically.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** SHL-REC-001

## Settings

### SHL-SET-001 — Settings dialog
- **User task:** Change program-wide preferences in one place.
- **Behavior:** A modal dialog with a category list on the left (General, Grid, Page, Deck, Save & Recovery, Language & Region, Accessibility, Advanced) and the options of the selected category on the right. OK applies and persists, Cancel discards. Changes that need a restart are labeled. Each editor contributes its own category. Options defined in other files (for example XCT-ASV-003, XCT-LOC-002) appear in the category named in their entry.
- **UI location:** Launcher › Settings; File › Options in each editor.
- **Inputs/outputs:** Reads and writes the settings file (SHL-PRT-004).
- **Edge cases:** Invalid values (for example negative numbers) are rejected inline. If the settings file is corrupt, the program starts with defaults and keeps a renamed copy of the bad file.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** SHL-PRT-004

### SHL-SET-002 — User name and initials
- **User task:** Set the author name stored in new files and shown on comments and revisions.
- **Behavior:** Free-text "User name" and "Initials". They are used as the author in document properties of new files, in comments (PAG-REV, GRD and DCK comment features) and in tracked changes. Unlike the reference, no account sign-in can override them, since there are no accounts.
- **UI location:** Settings › General › Personalize.
- **Inputs/outputs:** Two strings. They are written into `docProps/core.xml` › `dc:creator` / `cp:lastModifiedBy` on save.
- **Edge cases:** An empty user name falls back to the OS login name, or to "Author" if that is unavailable [product decision; see OQ list].
- **OOXML mapping:** `docProps/core.xml` › `dc:creator`, `cp:lastModifiedBy`
- **Tier:** MVP
- **Depends on:** SHL-SET-001

### SHL-SET-003 — Default save folder
- **User task:** Choose where Save As starts for new documents.
- **Behavior:** Folder path setting ("Default local file location"). The Save As dialog for a never-saved document opens there. For a saved document, Save As opens in the document's own folder. In portable mode the default is a `documents` folder inside the data folder, unless the user picks another location.
- **UI location:** Settings › Save & Recovery › Default file location.
- **Inputs/outputs:** Path string; paths inside the data folder are stored relative to it.
- **Edge cases:** A missing or unwritable folder falls back to the OS documents folder, with a notice.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** SHL-SET-001, SHL-PRT-001

### SHL-SET-004 — Default save format per editor
- **User task:** Save new files as ODF instead of OOXML by default, or the reverse.
- **Behavior:** Per editor, the user picks the format Save proposes for new documents: OOXML (default) or ODF.
- **UI location:** Settings › Save & Recovery › Save files in this format.
- **Inputs/outputs:** One enum per editor.
- **Edge cases:** Saving to a format that cannot hold some content shows the loss warning defined in the file-io files.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** SHL-SET-001

### SHL-SET-005 — New-document defaults
- **User task:** Make new documents start with preferred settings.
- **Behavior:** Grid: default body font, font size, number of sheets (reference default is 1) and default view. Page: default style set and page size. Deck: default slide size (16:9 or 4:3). Values apply only to documents created afterwards.
- **UI location:** Settings › Grid / Page / Deck › When creating new documents.
- **Inputs/outputs:** Settings values.
- **Edge cases:** A font that is not installed shows as unavailable and is substituted (XCT-FNT-002).
- **OOXML mapping:** Applied as normal document content: `xl/styles.xml` default font, `word/styles.xml` docDefaults, `ppt/presentation.xml` › `p:sldSz`
- **Tier:** V1
- **Depends on:** SHL-SET-001, SHL-LCH-002

### SHL-SET-006 — Application color theme
- **User task:** Use a light or dark program UI.
- **Behavior:** UI theme choice: Light, Dark, or Follow system. It changes only the program chrome (ribbon, panes, dialogs), never document content or printed output.
- **UI location:** Settings › General › Appearance.
- **Inputs/outputs:** Enum setting.
- **Edge cases:** High-contrast mode in the OS overrides the theme (XCT-ACC-003).
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** SHL-SET-001

### SHL-SET-007 — UI language
- **User task:** Run the program UI in the user's language.
- **Behavior:** A language picker lists the bundled translation packs. A change applies after restart. The UI language is separate from the formula-function language and from the regional format (XCT-LOC-001, XCT-LOC-004).
- **UI location:** Settings › Language & Region.
- **Inputs/outputs:** Locale identifier.
- **Edge cases:** A missing string in a pack falls back to English.
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** SHL-SET-001, XCT-LOC-008

## Portable storage

### SHL-PRT-001 — Portable data folder layout
- **User task:** Carry the program and its settings on a USB stick, or run it without installation or admin rights.
- **Behavior:** All state the program writes, except documents the user saves elsewhere, goes into one **data folder**. By default the data folder is a `data` folder next to the executable. Proposed structure:

```text
<data folder>/
  settings.<ext>          program settings (SHL-PRT-004)
  recent.<ext>            recent/pinned files (SHL-REC-001)
  recovery/               autorecover snapshots (XCT-ASV-001)
  templates/              user templates (SHL-LCH-007)
  dictionaries/           spelling dictionaries (XCT-SPL-001)
  fonts/                  user-added fonts (XCT-FNT-003)
  documents/              default save folder (SHL-SET-003)
  logs/                   local diagnostic logs, never transmitted
```

- **UI location:** Status line of the launcher shows the data folder path; Settings › Advanced › Data folder.
- **Inputs/outputs:** Folder path.
- **Edge cases:** On macOS an app bundle may live in a translocated, read-only location when started from a quarantined download [UNVERIFIED]. See SHL-PRT-002 for the fallback. The serialization format of settings files is an open question.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** none

### SHL-PRT-002 — Choosing and falling back on a data folder
- **User task:** Keep working when the program's own folder is read-only, or choose where data is kept.
- **Behavior:** At start the program resolves the data folder in this order: (1) a path given by a command-line option, (2) a path stored in a small pointer file next to the executable, (3) `data/` next to the executable. If the chosen folder is not writable, a dialog offers to pick another folder or to continue read-only, with no recent list, settings changes or recovery. The program never writes to the registry, to user-profile application-data locations or to system folders, unless the user explicitly picks such a folder.
- **UI location:** Start-up dialog when needed; Settings › Advanced › Data folder › Change...
- **Inputs/outputs:** Folder path; the pointer file.
- **Edge cases:** Moving the data folder copies its content and keeps the old copy until the copy succeeds. Two running copies of the program sharing one data folder must not corrupt it (single writer; see SHL-WIN-004). The exact default location is an open question.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** SHL-PRT-001

### SHL-PRT-003 — No traces outside chosen locations
- **User task:** Use the program on a shared or locked-down computer without leaving data behind.
- **Behavior:** Apart from user documents and the data folder, the program may write only to the OS temporary folder, and it deletes its temporary files on normal exit. It sets no OS-level file associations, start-menu entries or autostart entries unless the user asks (SHL-LCH-004). It sends no network traffic at all (`kb/01_scope-glossary.md` §1).
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** After a crash, leftover temporary files are cleaned on the next start. The OS itself may record recently opened files in its own lists, which is outside the program's control.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** SHL-PRT-001

### SHL-PRT-004 — Settings file
- **User task:** Back up, copy or reset preferences.
- **Behavior:** All settings are stored in one human-readable text file in the data folder, with a format-version field. On upgrade, older versions are migrated automatically, and a copy of the previous file is kept. Deleting the file restores defaults.
- **UI location:** Settings › Advanced › Reset all settings.
- **Inputs/outputs:** Settings file.
- **Edge cases:** Unknown keys from a newer version are preserved and not deleted. A corrupt file is renamed and replaced by defaults (SHL-SET-001).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** SHL-PRT-001

## Windows and documents

### SHL-WIN-001 — One window per document
- **User task:** Work on several documents side by side.
- **Behavior:** Each open document has its own top-level window with its own ribbon, title (file name plus editor name) and close button. Windows can be moved to different monitors.
- **UI location:** OS window management.
- **Inputs/outputs:** none
- **Edge cases:** Closing the last editor window returns to the launcher if it was used at start-up; otherwise the program exits [product decision; see OQ list].
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** SHL-LCH-002

### SHL-WIN-002 — Switch between open documents
- **User task:** Jump to another open document.
- **Behavior:** A "Switch Windows" list (View tab) shows every open document across all three editors. Picking one brings its window to the front.
- **UI location:** View › Window › Switch Windows in every editor.
- **Inputs/outputs:** none
- **Edge cases:** Unsaved documents are marked in the list.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** SHL-WIN-001

### SHL-WIN-003 — Close with unsaved changes
- **User task:** Avoid losing edits when closing.
- **Behavior:** Closing a window, or quitting, while a document has unsaved changes shows a prompt with Save, Don't Save and Cancel. On quit, each modified document is asked about in turn.
- **UI location:** Window close button; File › Close; Ctrl+W / Ctrl+F4 (editor shortcut files).
- **Inputs/outputs:** none
- **Edge cases:** An untitled document's Save opens Save As. If the save fails, the window stays open. Don't Save discards autorecover data for that document (XCT-ASV-002).
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** SHL-WIN-001

### SHL-WIN-004 — Single running instance
- **User task:** Open a second file without starting a second copy of the program.
- **Behavior:** Launching the executable while it is already running with the same data folder passes the file arguments to the running instance and exits.
- **UI location:** none
- **Inputs/outputs:** Inter-process hand-over.
- **Edge cases:** A different data folder (SHL-PRT-002) may run a separate instance.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** SHL-LCH-004, SHL-PRT-002

### SHL-WIN-005 — About and third-party notices
- **User task:** See the version and the licenses of bundled components.
- **Behavior:** The About dialog shows product name, version, build date, data folder path and a scrollable list of third-party licenses, including bundled fonts (XCT-FNT-003). It has no update check.
- **UI location:** File › Account/About; launcher › ? menu.
- **Inputs/outputs:** none
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** SHL-LCH-001

## Sources
- https://support.microsoft.com/en-us/office/customize-the-list-of-recently-used-files-in-office-apps-b70b195a-eaba-4750-87d3-d9723820137e
- https://support.microsoft.com/en-us/office/turn-off-the-start-screen-1f2834b4-09d4-490d-9c04-5d9f1b25ff70
- https://support.microsoft.com/en-us/excel/customize-how-excel-starts
- https://support.microsoft.com/en-US/Office/foundations-experiences/office-options-the-general-tab
- https://support.microsoft.com/en-us/office/customize-the-save-experience-in-office-786200a7-f5f2-4d26-a3ae-b78c60dd5d3b
- https://support.microsoft.com/en-us/office/collab-files/save-back-up-and-recover-a-file-in-microsoft-office
