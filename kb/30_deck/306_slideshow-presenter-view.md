---
id: DCK-SHW
title: Deck slide show, presenter view and delivery
app: deck
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/30_deck/305_transitions-animations.md, kb/30_deck/301_slides-and-layouts.md, kb/30_deck/300_ui-layout.md, kb/30_deck/307_shortcuts.md, kb/30_deck/308_file-io.md]
sources_count: 23
---

# Deck slide show, presenter view and delivery

Slide Show plays the presentation full screen for the audience. Presenter View is a second, private screen that shows the speaker the current and next slide, the notes and a timer. Both run fully offline. The Presenter View wireframe is in `300_ui-layout.md` (DCK-UI).

**Planner note:**
- Multi-monitor handling (detecting displays, choosing which one shows the audience view, extended versus mirrored desktop) is platform-specific and must be abstracted.
- The show renderer must keep frame timing smooth for transitions and animations (DCK-ANI) at display resolution.

### DCK-SHW-001 — Start, navigate and end a slide show
- **User task:** Present the slides.
- **Behavior:**
  - Start:
    - F5 starts from the beginning (Mac Cmd+Shift+Return).
    - Shift+F5 starts from the current slide (Mac Cmd+Return).
    - Alt+F5 starts in Presenter View (Mac Option+Return).
  - Next animation or slide: N, Enter, Page Down, Right, Down or Space.
  - Previous animation or slide: P, Page Up, Left, Up or Backspace.
  - Jumps:
    - Type a slide number, then Enter, to go to that slide.
    - Home and End go to the first and last slide.
    - H shows the next slide if it is hidden.
    - Ctrl+S opens All Slides.
  - The context menu (Shift+F10 or right-click) offers navigation and tools. F1 lists the shortcuts.
  - Esc ends the show.
- **UI location:** Slide Show tab › Start Slide Show; status bar Slide Show button.
- **Inputs/outputs:** Full-screen show.
- **Edge cases:** Hidden slides are skipped (DCK-SLD-008). When there is a single monitor, the show uses it. After the last slide, a black "end of slide show" screen appears [UNVERIFIED].
- **OOXML mapping:** none (reads the presentation); show settings DCK-SHW-002.
- **Tier:** MVP
- **Depends on:** DCK-SLD-001, DCK-ANI-008

### DCK-SHW-002 — Set Up Slide Show
- **User task:** Configure how the show runs.
- **Behavior:** The Set Up Show dialog has these groups:
  - Show type: Presented by a speaker (full screen); Browsed by an individual (window); Browsed at a kiosk (full screen, which implies looping until Esc).
  - Show options: loop continuously until Esc; show without narration; show without animation; pen color; laser pointer color.
  - Show slides: all, a from–to range, or a custom show.
  - Advance slides: manually, or using timings if present.
  - Monitors: the monitor for the show, resolution [UNVERIFIED option], and "Use Presenter View".
- **UI location:** Slide Show › Set Up › Set Up Slide Show.
- **Inputs/outputs:** Presentation properties.
- **Edge cases:** Kiosk mode ignores clicks for advancing and needs timings, or links on the slides, to move on.
- **OOXML mapping:** Presentation properties part `p:presentationPr` › `p:showPr` (`@loop`, `@showNarration`, `@showAnimation`, `@useTimings`; show-type children such as `p:present`, `p:browse`, `p:kiosk` [UNVERIFIED names]; slide range `p:sldRg` (`@st`, `@end`) or `p:custShow` (`@id`); `p:penClr`).
- **Tier:** V1
- **Depends on:** DCK-SHW-001

### DCK-SHW-003 — Presenter View
- **User task:** See notes and what comes next while the audience sees only the slide.
- **Behavior:**
  - With two displays, Presenter View starts automatically on the presenter's screen. With one display, it can be shown from the control bar.
  - It shows:
    - The current slide, the next slide or next animation step, and the speaker notes, with adjustable text size and scrolling.
    - An elapsed timer that starts with the show and can be paused or reset, plus the clock and a slide counter.
  - Tools: pen and laser pointer tools, See all slides, Zoom into slide, Black or unblack slide show, Previous and Next.
  - Settings: Display Settings › Swap Presenter View and Slide Show, Duplicate Slide Show [UNVERIFIED label], and Hide Presenter View.
  - Keyboard: F6 cycles the regions, Tab cycles the tools within a region, and Ctrl+Up/Down and Ctrl+Page Up/Down scroll the notes.
- **UI location:** Slide Show › Monitors › Use Presenter View; Alt+F5.
- **Inputs/outputs:** Second window.
- **Edge cases:** Notes can be edited in Presenter View [UNVERIFIED]. Subtitles (live captions) are OUT (DCK-SHW-011). The presenter must be able to swap displays quickly if Presenter View appears on the wrong screen.
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** DCK-SHW-001, DCK-SLD-012

### DCK-SHW-004 — Blank screen
- **User task:** Pause the audience's attention.
- **Behavior:** B or Period shows a black screen, and W or Comma a white screen; pressing the same key again returns to the slide (Mac also Shift+B and Shift+W). Presenter View offers a Black or unblack button.
- **UI location:** Slide Show; Presenter View.
- **Inputs/outputs:** Display state.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** MVP
- **Depends on:** DCK-SHW-001

### DCK-SHW-005 — Laser pointer, pen and ink annotations
- **User task:** Point at and mark up slides while presenting.
- **Behavior:**
  - Keys: Ctrl+L starts the laser pointer; Ctrl+P switches to a pen; Ctrl+E to an eraser; Ctrl+A back to the arrow. Ctrl+H hides the pointer and Ctrl+M shows or hides ink markup. E erases all annotations on the slide.
  - The highlighter and ink colors are chosen from the control bar or the Presenter View tools.
  - Esc turns off the pen, laser or highlighter.
  - When the show ends, the user is asked whether to keep the annotations as ink objects [UNVERIFIED prompt].
- **UI location:** Control bar; Presenter View tools; context menu › Pointer Options.
- **Inputs/outputs:** Ink annotations (optional keep).
- **Edge cases:** Kept annotations become ink objects. They are rendered and preserved, but ink editing is OUT (PAG-IMG-018).
- **OOXML mapping:** Kept ink stored as ink content parts [UNVERIFIED].
- **Tier:** V1
- **Depends on:** DCK-SHW-001

### DCK-SHW-006 — Zoom into slide during the show
- **User task:** Magnify a detail of a slide.
- **Behavior:** Zoom into slide (magnifier in Presenter View or the control bar) magnifies the area the pointer chooses. The view can be panned, and Esc or a click returns to normal [UNVERIFIED interaction].
- **UI location:** Presenter View; control bar.
- **Inputs/outputs:** View state.
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** V2
- **Depends on:** DCK-SHW-003

### DCK-SHW-007 — Media controls during the show
- **User task:** Control audio and video while presenting.
- **Behavior:**
  - Play/pause: Alt+P or Ctrl+Space. Stop: Alt+Q.
  - Volume: Alt+Up and Alt+Down. Mute: Alt+U.
  - Seek: Alt+Shift+Page Down and Alt+Shift+Page Up move 3 seconds; Alt+Shift+Right and Alt+Shift+Left move 0.25 seconds and pause.
  - Bookmarks: Alt+End and Alt+Home go to the next and previous bookmark.
  - On-object media controls appear on hover, and an audio and subtitle-track menu is available for videos that have multiple tracks.
- **UI location:** Media object controls during the show.
- **Inputs/outputs:** Playback state.
- **Edge cases:** Media that cannot be decoded shows its poster frame.
- **OOXML mapping:** none
- **Tier:** V1
- **Depends on:** DCK-OBJ-012, DCK-OBJ-013

### DCK-SHW-008 — Hyperlinks and action buttons during the show
- **User task:** Jump to other slides, files or web pages from a slide.
- **Behavior:** Hyperlinks on text or objects, and action settings (on click or on mouse over: go to next, previous, first or last slide, a specific slide, a custom show, a URL or a file, or play a sound), run during the show. Tab and Shift+Tab move between hotspots, and Enter activates one. Web addresses are handed to the operating system's default handler; the product itself makes no network calls.
- **UI location:** Insert › Links › Link, Action; show interaction.
- **Inputs/outputs:** Navigation.
- **Edge cases:** "Run program" and "run macro" actions are OUT (security and macros).
- **OOXML mapping:** `a:hlinkClick`, `a:hlinkHover` (`@action` such as `ppaction://hlinkshowjump?jump=nextslide`, `@r:id`) [UNVERIFIED action strings].
- **Tier:** V1
- **Depends on:** DCK-SHW-001, PAG-REF-009

### DCK-SHW-009 — Custom shows
- **User task:** Present a subset of slides for a particular audience.
- **Behavior:** Custom Slide Show › Custom Shows › New defines a named, ordered subset of slides. Custom shows can be started directly, chosen in Set Up Show, or linked from slides ("hyperlinked custom shows", optionally with "show and return").
- **UI location:** Slide Show › Start Slide Show › Custom Slide Show.
- **Inputs/outputs:** Custom show list.
- **Edge cases:** Deleting a slide removes it from all custom shows.
- **OOXML mapping:** `p:custShowLst/p:custShow` (`@name`, `@id`) › `p:sldLst/p:sld/@r:id` [UNVERIFIED children].
- **Tier:** V2
- **Depends on:** DCK-SHW-002

### DCK-SHW-010 — Rehearse timings and record narration
- **User task:** Make the show advance by itself, or add a voice-over.
- **Behavior:**
  - Rehearse Timings runs the show with a timer and stores each slide's time. The keys T (new timing), O (original timing), M (mouse click advance) and R (re-record) apply while rehearsing.
  - Record Slide Show records audio narration and timings per slide, from the beginning or from the current slide, with notes shown as a teleprompter.
  - Timings appear under each slide in the Slide Sorter.
  - Camera video, Cameo and background blur are OUT.
- **UI location:** Slide Show › Set Up › Rehearse Timings, Record.
- **Inputs/outputs:** Slide advance times; narration audio per slide.
- **Edge cases:** Clearing timings and narration on the current slide or all slides is offered.
- **OOXML mapping:** `p:transition/@advTm`; narration as embedded audio with timing nodes [UNVERIFIED].
- **Tier:** V2
- **Depends on:** DCK-ANI-009, DCK-OBJ-013

### DCK-SHW-011 — Online and AI presentation features
- **User task:** Live captions and translation, Speaker Coach, presenting through online meetings, phone remote control.
- **Behavior:** Not supported:
  - Live captions and subtitles, which need an internet connection.
  - Speaker Coach.
  - Online presenting and meeting integration.
  - Phone-based remote control and laser pointer.
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** none
- **OOXML mapping:** none
- **Tier:** OUT (requires online services; violates the offline constraint)
- **Depends on:** DCK-SHW-003

### DCK-SHW-012 — PowerPoint Show files open straight into the show
- **User task:** Send a presentation that starts playing when opened.
- **Behavior:** Saving as a Show file (`.ppsx`) produces a file that opens directly into Slide Show and returns to the desktop when the show ends. Opening one for editing uses File › Open [UNVERIFIED reference mechanism].
- **UI location:** File › Save As › type "Deck Show (.ppsx)"; opening a `.ppsx`.
- **Inputs/outputs:** `.ppsx` package.
- **Edge cases:** none
- **OOXML mapping:** Slideshow main content type [UNVERIFIED exact string].
- **Tier:** V1
- **Depends on:** DCK-IO-002, DCK-SHW-001

## Sources
- https://support.microsoft.com/en-us/office/start-the-presentation-and-see-your-notes-in-presenter-view-4de90e28-487e-435c-9401-eb49a3801257
- https://support.microsoft.com/en-us/powerpoint/training/use-presenter-view-in-powerpoint
- https://support.microsoft.com/en-us/powerpoint/turn-your-mouse-into-a-laser-pointer
- https://support.microsoft.com/en-us/office/use-keyboard-shortcuts-to-deliver-powerpoint-presentations-1524ffce-bd2a-45f4-9a7f-f18b992b93a0
- https://support.microsoft.com/en-us/powerpoint/draw-on-slides-during-a-presentation
- https://support.microsoft.com/en-us/office/choose-the-right-view-for-the-task-in-powerpoint-21332d8d-adbc-4717-a2c6-e25a697b40e9
- https://support.microsoft.com/en-us/accessibility/powerpoint/use-a-screen-reader-to-show-your-presentation-with-powerpoint
- https://support.microsoft.com/en-us/office/create-a-self-running-presentation-57fc41ae-f36a-4fb5-94a3-52d5bc466037
- https://support.microsoft.com/en-us/powerpoint/present-on-multiple-monitors-and-view-speaker-notes-privately
- https://support.microsoft.com/en-us/powerpoint/start-a-presentation-automatically-with-a-powerpoint-show
- https://support.microsoft.com/en-us/powerpoint/present-with-real-time-automatic-captions-or-subtitles-in-powerpoint
- https://support.microsoft.com/en-gb/office/create-and-present-a-custom-show-09d4d340-3c47-4125-b177-0de3be462c5d
- https://support.microsoft.com/en-us/office/record-a-slide-show-with-narration-and-slide-timings-0b9502c6-5f6c-40ae-b1e7-e47d8741161c
- https://support.microsoft.com/en-us/powerpoint/rehearse-your-slide-show-with-speaker-coach
- https://support.microsoft.com/en-us/powerpoint/go-to-a-slide-when-delivering-your-presentation
- https://support.microsoft.com/en-us/powerpoint/present-your-slide-show
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.presentationproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.showproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.sliderange
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.customshowreference
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.customshowlist
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.customshow
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.pencolor
