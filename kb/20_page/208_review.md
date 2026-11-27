---
id: PAG-REV
title: Page review: comments, tracked changes, compare, protection, proofing
app: page
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/20_page/207_references.md, kb/20_page/210_file-io.md, kb/40_cross-cutting.md, kb/02_launcher-and-shell.md, kb/20_page/200_ui-layout.md]
sources_count: 33
---

# Page review: comments, tracked changes, compare, protection, proofing

Review features let several people annotate and revise a document by exchanging files. There is no co-authoring, cloud sharing or @mention notification, because the product is offline. The author name and initials on comments and revisions come from SHL-SET-002.

**Planner note:**
- Tracked changes must be represented in the document model itself, not computed as a diff, because accept and reject work change by change.
- The editor, the layout engine (markup views) and every editing command must know about revision marks, including edits made inside tracked text.
- This is one of the most intricate parts of Page. Fidelity with received documents (which may contain revisions) requires at least display and accept/reject at MVP.

### PAG-REV-001 — Comments
- **User task:** Add remarks and discuss them without changing the text.
- **Behavior:**
  - New Comment (Ctrl+Alt+M) anchors a comment to the selection or the insertion point. The comment is written in a card and committed with Post (Ctrl+Enter).
  - Comments form threads: Reply, Edit, Delete thread, Resolve and Reopen. Resolved threads stay in the document but are inactive.
  - Views: Contextual, where cards sit beside their anchors and resolved threads are hidden, and List, a pane with all active and resolved threads.
  - Previous and Next navigate between comments. Delete All Comments removes them all.
- **UI location:** Review › Comments; Insert › Comment; the Comments button near the ribbon.
- **Inputs/outputs:** Comment threads with author, initials and date.
- **Edge cases:** @mentions are stored as plain text, because no notification is possible (OUT). Received legacy comments (without threads) are shown as single comments. Printing can include or exclude markup (XCT-PRN-001).
- **OOXML mapping:** `w:commentRangeStart`/`w:commentRangeEnd` (`@w:id`), `w:commentReference`; `word/comments.xml` (`w:comments/w:comment` with `@w:author`, `@w:initials`, `@w:date`); threads and resolution in `w15:commentsEx/w15:commentEx` (`@w15:paraId`, `@w15:paraIdParent`, `@w15:done`); authors in `w15:people/w15:person`; durable IDs in a further extension part [UNVERIFIED part name].
- **Tier:** MVP
- **Depends on:** SHL-SET-002, PAG-TXT-001

### PAG-REV-002 — Track Changes
- **User task:** Record edits so that others can review them.
- **Behavior:** Track Changes (Ctrl+Shift+E) is a document setting with two modes, For Everyone and Just Mine [UNVERIFIED that "Just Mine" applies to file-based workflows]. While it is on:
  - Insertions, deletions, moves, and formatting changes to text, paragraphs, tables and sections are recorded with author and time.
  - Deleted text stays visible in markup views.
  - Edits inside another author's insertion are attributed correctly.
- **UI location:** Review › Tracking › Track Changes; status bar indicator.
- **Inputs/outputs:** Revision marks.
- **Edge cases:** Turning tracking off keeps the existing revisions. Changes made before tracking was on are not recorded. Moved text is recorded as a move pair.
- **OOXML mapping:** `w:settings/w:trackRevisions`; `w:ins`, `w:del` (with `w:delText`), `w:moveFrom`/`w:moveTo` with range markers, `w:rPrChange`, `w:pPrChange`, and table/section property change elements (`@w:author`, `@w:date`, `@w:id`).
- **Tier:** MVP
- **Depends on:** PAG-REV-001

### PAG-REV-003 — Markup views and display options
- **User task:** See the document with or without changes.
- **Behavior:**
  - Display for Review offers four views:
    - Simple Markup: a line in the margin marks changed lines.
    - All Markup: colors, underlines and strikethroughs per reviewer.
    - No Markup: the result as if all changes were accepted, without deleting them.
    - Original: the document before the changes.
  - Show Markup filters what is displayed: comments, insertions and deletions, formatting, and specific reviewers. Its Balloons option chooses between Show Revisions in Balloons, Show All Revisions Inline, and Show Only Formatting in Balloons.
  - Balloons need the print layout view.
  - The Reviewing Pane lists all changes, vertically or horizontally [UNVERIFIED orientation options].
- **UI location:** Review › Tracking.
- **Inputs/outputs:** View state.
- **Edge cases:** No Markup and Original only hide the changes; they reappear when the document is reopened in a markup view.
- **OOXML mapping:** `w:settings/w:revisionView` (`@w:markup`, `@w:comments`, `@w:insDel`, `@w:formatting`, `@w:inkAnnotations`).
- **Tier:** MVP
- **Depends on:** PAG-REV-002

### PAG-REV-004 — Accept and reject changes
- **User task:** Finalize revisions.
- **Behavior:** Accept and Reject apply to the current change and move to the next one. Drop-downs offer: accept or reject this change; all changes shown; all changes; all changes and stop tracking. Previous and Next navigate without deciding. Right-clicking a change offers accept or reject.
- **UI location:** Review › Changes.
- **Inputs/outputs:** Document edits.
- **Edge cases:** Hiding markup does not remove revisions; only accepting or rejecting does. Accept/reject on a selection covers all changes in it. Locked tracking (PAG-REV-005) disables these commands.
- **OOXML mapping:** Removal of revision elements and application of their content.
- **Tier:** MVP
- **Depends on:** PAG-REV-002

### PAG-REV-005 — Lock tracking
- **User task:** Stop others from turning off Track Changes.
- **Behavior:** Lock Tracking sets an optional password. While locked, tracking cannot be turned off and changes cannot be accepted or rejected.
- **UI location:** Review › Tracking › Track Changes › Lock Tracking.
- **Inputs/outputs:** Protection setting.
- **Edge cases:** This is not encryption. The password is stored as a salted hash and cannot be recovered.
- **OOXML mapping:** `w:settings/w:documentProtection` (`@w:edit="trackedChanges"`, `@w:enforcement`, hash attributes).
- **Tier:** V1
- **Depends on:** PAG-REV-002, PAG-REV-008

### PAG-REV-006 — Compare documents (legal blackline)
- **User task:** See what changed between two versions of a file.
- **Behavior:**
  - Compare selects an original and a revised document and a label for the changes.
  - Options: compare moves, comments, formatting, case changes, white space, tables, headers and footers, footnotes, text boxes and fields [UNVERIFIED full list]; show changes at character or word level; show the result in a new document (default), the original or the revised one.
  - The result shows the differences as tracked changes, attributed to the label. The source files are unchanged.
- **UI location:** Review › Compare › Compare.
- **Inputs/outputs:** New document with revisions.
- **Edge cases:** Existing tracked changes in the inputs are accepted for the comparison after confirmation.
- **OOXML mapping:** As PAG-REV-002 (output).
- **Tier:** V2
- **Depends on:** PAG-REV-002

### PAG-REV-007 — Combine revisions from several reviewers
- **User task:** Merge reviewers' copies into one document.
- **Behavior:** Combine merges the revisions from a revised copy into the original, keeping per-author attribution, and can be repeated for each reviewer.
- **UI location:** Review › Compare › Combine.
- **Inputs/outputs:** Document with combined revisions.
- **Edge cases:** Conflicting changes to the same text are all shown as revisions.
- **OOXML mapping:** As PAG-REV-002.
- **Tier:** V2
- **Depends on:** PAG-REV-006

### PAG-REV-008 — Restrict editing
- **User task:** Allow only certain kinds of edits.
- **Behavior:** The Restrict Editing pane offers:
  - Formatting restrictions: limit formatting to a selection of styles.
  - Editing restrictions: allow only No changes (read only), Tracked changes, Comments, or Filling in forms.
  - Exceptions: parts that Everyone (or named groups) may edit.
  - Start enforcement, with an optional password; Stop Protection removes it.

  Without a password, anyone can stop protection.
- **UI location:** Review › Protect › Restrict Editing.
- **Inputs/outputs:** Protection settings; editable ranges.
- **Edge cases:** Named-user exceptions that rely on account authentication are kept but cannot be verified offline; the product treats them as "Everyone" for display and keeps them [product decision].
- **OOXML mapping:** `w:settings/w:documentProtection` (`@w:edit` none | readOnly | comments | trackedChanges | forms, `@w:formatting`, `@w:enforcement`, hash and salt attributes); `w:permStart`/`w:permEnd` (`@w:edGrp`, `@w:ed`).
- **Tier:** V1
- **Depends on:** PAG-REV-002, PAG-REF-015

### PAG-REV-009 — Mark as Final and read-only recommendation
- **User task:** Signal that a document is finished.
- **Behavior:** Mark as Final makes the document read-only: typing, editing commands and proofing marks are disabled, and a message discourages editing. A notice bar offers to edit anyway [UNVERIFIED button label]. It is not a security feature. Saving with "read-only recommended" asks on open whether to open read-only [UNVERIFIED Page path; see GRD-IO-013 for the Grid equivalent].
- **UI location:** File › Info › Protect Document.
- **Inputs/outputs:** Document property and settings.
- **Edge cases:** Anyone can remove the status.
- **OOXML mapping:** Custom property `_MarkAsFinal` in `docProps/custom.xml` [UNVERIFIED]; `w:settings/w:writeProtection` (`@w:recommended`) [UNVERIFIED].
- **Tier:** V2
- **Depends on:** PAG-IO-001

### PAG-REV-010 — Spelling, grammar and the Editor pane
- **User task:** Find and fix spelling mistakes.
- **Behavior:** Words not found are underlined as you type (XCT-SPL-001). F7 opens the proofing pane with suggestions, Ignore Once, Ignore All, Add to Dictionary and Change All. Grammar and style checking, and refinement suggestions, are OUT (they need language-analysis services or large models). The proofing language comes from PAG-TXT-006.
- **UI location:** Review › Proofing › Spelling; F7; context menu on underlined words.
- **Inputs/outputs:** Corrections; user dictionary in the data folder.
- **Edge cases:** Text marked "Do not check spelling" is skipped. Hidden text is not checked.
- **OOXML mapping:** `w:noProof`; `w:settings/w:proofState` [UNVERIFIED].
- **Tier:** V1
- **Depends on:** XCT-SPL-001, PAG-TXT-006

### PAG-REV-011 — Word count
- **User task:** Know how long the document is.
- **Behavior:** The status bar shows the word count for the document, or "selected of total" for a selection. Clicking it opens Word Count: pages, words, characters (with and without spaces), paragraphs and lines, plus a check box to include text boxes, footnotes and endnotes [UNVERIFIED check box label].
- **UI location:** Status bar; Review › Proofing › Word Count.
- **Inputs/outputs:** Statistics.
- **Edge cases:** Word segmentation for scripts without spaces (for example Chinese) follows Unicode rules [product decision].
- **OOXML mapping:** `docProps/app.xml` statistics (`Words`, `Characters`, `Pages`…) updated on save [UNVERIFIED element names].
- **Tier:** MVP
- **Depends on:** PAG-UI-001

### PAG-REV-012 — Document Inspector
- **User task:** Remove hidden or personal data before sharing.
- **Behavior:** Check for Issues › Inspect Document inspects comments, revisions and versions; document properties and personal information; custom XML data; headers, footers and watermarks; invisible content; and hidden text [UNVERIFIED full inspector list]. Each finding has Remove All. Running it on a copy is advised, because removal may not be reversible.
- **UI location:** File › Info › Check for Issues › Inspect Document.
- **Inputs/outputs:** Cleaned document.
- **Edge cases:** none
- **OOXML mapping:** Removal of the corresponding parts and elements.
- **Tier:** V2
- **Depends on:** PAG-REV-001, PAG-REV-002, GRD-IO-016

### PAG-REV-013 — Co-authoring, sharing and cloud review
- **User task:** Edit together in real time or share through the cloud.
- **Behavior:** Not supported. Co-authoring, @mention notifications, sharing links and cloud version history need online services.
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** Co-authoring metadata in received files is preserved.
- **OOXML mapping:** Preserved as stored.
- **Tier:** OUT (requires online services; violates the offline constraint)
- **Depends on:** PAG-REV-001

## Sources
- https://support.microsoft.com/en-us/office/track-changes-in-word-197ba630-0f5f-4a8e-9a77-3712475e806a
- https://support.microsoft.com/en-us/word/accept-or-reject-tracked-changes-in-word
- https://support.microsoft.com/en-us/office/review-changes-with-track-markup-9c13e991-6ed3-49a6-a73e-2e838092ab0b
- https://support.microsoft.com/en-us/office/use-a-screen-reader-to-track-and-review-changes-in-a-document-in-word-8d415281-6ef2-41ea-8532-38e410be5988
- https://support.microsoft.com/en-us/word/using-modern-comments-in-word
- https://support.microsoft.com/en-us/word/give-and-receive-feedback-in-word
- https://support.microsoft.com/en-us/office/compare-document-differences-using-the-legal-blackline-option-dbfc7351-4022-43a2-a0c4-54d1898702a0
- https://support.microsoft.com/en-us/word/allow-changes-to-parts-of-a-protected-word-document
- https://support.microsoft.com/en-us/word/make-a-document-read-only-in-word
- https://support.microsoft.com/en-us/word/create-a-form-in-word-that-users-can-complete-or-print
- https://support.microsoft.com/en-au/office/help-prevent-changes-to-a-final-version-of-a-file-b1af610f-f172-42c9-85fc-a178a503cc81
- https://support.microsoft.com/en-us/word/training/show-word-count
- https://support.microsoft.com/en-us/office/collab-files/remove-hidden-data-and-personal-information-by-inspecting-documents-presentations-or-workbooks
- https://support.microsoft.com/en-us/accessibility/word/keyboard-shortcuts-in-word
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.insertedrun
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.deletedrun
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.deletedtext
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.runpropertieschange
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.paragraphpropertieschange
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.moveto
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.movefrom
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.trackrevisions
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.commentrangestart
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.commentreference
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.comments
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.comment
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.documentprotection
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.documentprotectionvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.permstart
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.revisionview
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2013.word.commentex
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2013.word.commentsex
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2013.word.person
