---
id: DCK-ANI
title: Deck transitions and animations
app: deck
tiers_present: [MVP, V1, V2]
related_files: [kb/30_deck/306_slideshow-presenter-view.md, kb/30_deck/303_text-shapes-images.md, kb/30_deck/304_tables-charts.md, kb/30_deck/300_ui-layout.md, kb/40_cross-cutting.md]
sources_count: 38
---

# Deck transitions and animations

A **transition** controls how a slide enters during the show, and therefore how the previous slide leaves. An **animation** makes an object on a slide enter, emphasize, exit or move along a path. Animations run in a timeline per slide, advanced by clicks or by timing. Both are played only in Slide Show and in previews (DCK-SHW).

**Planner note:**
- Playback needs a timeline engine (sequence of click groups, with-previous and after-previous nodes, delays, durations, repeats, triggers) and a compositor that can animate opacity, position, scale, rotation and clipping at display frame rate.
- Effect libraries and their names must be the product's own. Received presets are identified by preset class and ID, and unsupported ones fall back to a simple fade or appear [product decision].

### DCK-ANI-001 — Animation model and timeline
- **User task:** Make content appear when the presenter is ready.
- **Behavior:**
  - Each slide has a main sequence of effects. Each effect targets an object (or one of its paragraphs) and has:
    - A class: entrance, emphasis, exit or motion path.
    - A preset.
    - A start: On Click, With Previous, or After Previous.
    - A delay and a duration, plus repeat and rewind options.
  - Delay counts from the moment the start condition fires.
  - Interactive sequences run on triggers (DCK-ANI-007).
- **UI location:** Animations tab; Animation Pane (DCK-ANI-003).
- **Inputs/outputs:** Slide timing tree.
- **Edge cases:** Effects whose target was deleted are removed with it. Unknown effects from received files are kept and played as a fade [product decision].
- **OOXML mapping:** `p:sld/p:timing` › `p:tnLst` › `p:par` › `p:cTn` (`@nodeType` tmRoot | mainSeq | clickEffect | withEffect | afterEffect | interactiveSeq …, `@presetClass` entr | emph | exit | path | verb | mediacall, `@presetID`, `@presetSubtype`, `@dur`, `@repeatCount`, `@autoRev`, `@fill`) with behaviors (`p:set`, `p:anim`, `p:animEffect`, `p:animMotion`, `p:animScale`, `p:animRot`, `p:animClr`); `p:bldLst`.
- **Tier:** V1
- **Depends on:** DCK-OBJ-001

### DCK-ANI-002 — Apply, add and remove animation effects
- **User task:** Animate an object.
- **Behavior:**
  - Select an object, then pick an effect from the gallery, grouped as Entrance, Emphasis, Exit and Motion Paths. Choosing from the gallery replaces the object's effect; Add Animation adds another effect to the same object.
  - Effect Options sets direction, shape and sequence, for example By Paragraph or All at Once for text.
  - None removes all of an object's effects. Remove in the Animation Pane removes one.
  - Preview, and Play From in the pane, show the result.
  - Animation Painter copies effects from one object to others (Alt+Shift+C / Alt+Shift+V, DCK-KEY-007).
- **UI location:** Animations tab › Animation, Advanced Animation, Timing, Preview.
- **Inputs/outputs:** Timing tree edits.
- **Edge cases:** Picking a new effect without Add Animation replaces the existing one. The UI must make this clear.
- **OOXML mapping:** As DCK-ANI-001.
- **Tier:** V1
- **Depends on:** DCK-ANI-001

### DCK-ANI-003 — Animation Pane and timing
- **User task:** See and adjust the order and timing of effects.
- **Behavior:**
  - The Animation Pane lists the slide's effects in play order, numbered by click, with a timeline bar for each. Effects can be reordered (drag, Move Earlier, Move Later), multi-selected (Ctrl) and deleted.
  - Each effect's drop-down offers start options, Effect Options, Timing and Remove.
  - The Timing group sets Start, Duration and Delay. Repeat and Rewind when done playing are in the Timing dialog.
- **UI location:** Animations › Advanced Animation › Animation Pane.
- **Inputs/outputs:** Timing tree edits.
- **Edge cases:** With Previous runs together with the effect listed above it, and After Previous starts when that effect finishes.
- **OOXML mapping:** `p:cTn` (`@nodeType`, `@dur`, `@repeatCount`, `@autoRev`); `p:stCondLst/p:cond` (`@delay`, `@evt`).
- **Tier:** V1
- **Depends on:** DCK-ANI-002

### DCK-ANI-004 — Text animation by paragraph, word or letter
- **User task:** Reveal bullet points one at a time.
- **Behavior:** For text objects, Effect Options › Sequence offers As One Object, All at Once, or By Paragraph (a "build"). Grouping can go down to a chosen paragraph level. Effect Options › Enhancements › Animate text sets all at once, by word or by letter, with a delay between parts. Paragraphs can have individual timings.
- **UI location:** Effect Options; effect dialog › Effect and Text Animation tabs.
- **Inputs/outputs:** Build settings.
- **Edge cases:** none
- **OOXML mapping:** `p:bldP` (`@spid`, `@grpId`, `@build` whole | p | allAtOnce | cust, `@bldLvl`, `@animBg`, `@rev`); `p:iterate` (`@type`, by word or letter).
- **Tier:** V1
- **Depends on:** DCK-ANI-002

### DCK-ANI-005 — Motion paths
- **User task:** Move an object along a path.
- **Behavior:** Motion paths come in families (lines, arcs, turns, shapes, loops) plus a Custom Path drawn by the user; Esc stops drawing. Effect Options covers direction, Reverse Path Direction, and Locked or Unlocked origin. Edit Points adjusts the path. The path's start and end are shown on the slide.
- **UI location:** Animations › Motion Paths; Effect Options.
- **Inputs/outputs:** Path geometry.
- **Edge cases:** Paths can run off the slide.
- **OOXML mapping:** `p:animMotion` (`@path`, `@origin`, `@pathEditMode`, `@rAng`, `@ptsTypes`).
- **Tier:** V2
- **Depends on:** DCK-ANI-002

### DCK-ANI-006 — Effect options: sound, after animation, smoothing
- **User task:** Fine-tune an effect.
- **Behavior:** The effect dialog offers: sound (from a local file), After animation (dim to a color, hide after animation, hide on next click), and smooth start, smooth end and bounce end [UNVERIFIED full list].
- **UI location:** Effect dialog (Effect Options launcher).
- **Inputs/outputs:** Effect properties.
- **Edge cases:** none
- **OOXML mapping:** `p:cTn` (`@accel`, `@decel`, `p14:presetBounceEnd`); sound via `p:sndAc` or audio nodes [UNVERIFIED].
- **Tier:** V2
- **Depends on:** DCK-ANI-003

### DCK-ANI-007 — Triggers
- **User task:** Start an effect when a specific object is clicked or a media bookmark is reached.
- **Behavior:** Advanced Animation › Trigger offers "On Click of" an object, or "On Bookmark" in an audio or video clip (DCK-OBJ-014). Triggered effects form interactive sequences outside the main click order.
- **UI location:** Animations › Advanced Animation › Trigger.
- **Inputs/outputs:** Interactive sequences.
- **Edge cases:** A trigger object that is deleted removes the sequence.
- **OOXML mapping:** `p:cTn[@nodeType="interactiveSeq"]` with trigger conditions (`@evt` onClick | onMediaBookmark | onBegin …).
- **Tier:** V2
- **Depends on:** DCK-ANI-003

### DCK-ANI-008 — Slide transitions
- **User task:** Change slides with a visual effect.
- **Behavior:** The Transitions tab gallery applies a transition to the selected slides, with a preview. Effect Options sets the direction or variant. None removes the transition. Apply To All applies the current slide's transition and its timing to every slide.
- **UI location:** Transitions tab.
- **Inputs/outputs:** Slide transition.
- **Edge cases:** A transition describes how a slide enters, so removing the effect "between slides 2 and 3" means removing it from slide 3. Unsupported received transitions play as a fade.
- **OOXML mapping:** `p:sld/p:transition` (`@spd` slow | med | fast, `p14:dur`) with a child that names the effect (for example `p:fade`, `p:push`, `p:wipe`, `p:split`, `p:cover`, `p:zoom`); newer effects in `mc:AlternateContent` with a fallback.
- **Tier:** MVP
- **Depends on:** DCK-SLD-001

### DCK-ANI-009 — Transition timing, sound and auto-advance
- **User task:** Control transition speed and when slides advance.
- **Behavior:** Duration (seconds) sets the speed. Sound plays a sound from the list or "Other Sound" (a local file), optionally looping until the next sound. Advance Slide sets "On Mouse Click" and/or "After" a time; the After timer starts when the slide's last animation finishes.
- **UI location:** Transitions › Timing.
- **Inputs/outputs:** Transition timing.
- **Edge cases:** Auto-advance times are also produced by rehearsing (DCK-SHW).
- **OOXML mapping:** `p:transition` (`@advClick`, `@advTm`, `p14:dur`), `p:sndAc` › `p:stSnd` (`@loop`; sound reference `p:snd/@r:embed` [UNVERIFIED]).
- **Tier:** V1
- **Depends on:** DCK-ANI-008

### DCK-ANI-010 — Morph transition
- **User task:** Make objects glide smoothly between two slides.
- **Behavior:** Morph animates objects that appear on both slides (matched by identity or name) from their position, size, rotation and color on the first slide to those on the second. Effect Options can morph by objects, words or characters. Duplicating a slide and moving its objects is the usual workflow.
- **UI location:** Transitions › Morph.
- **Inputs/outputs:** Transition plus object matching.
- **Edge cases:** Older readers fall back to Fade. Matching rules (including the "!!" name prefix convention [UNVERIFIED]) must be specified.
- **OOXML mapping:** Morph transition element (`p159:morph`, `@option` byObject | byWord | byChar) inside `mc:AlternateContent` with a fade fallback [UNVERIFIED names].
- **Tier:** V2
- **Depends on:** DCK-ANI-008

### DCK-ANI-011 — Play animations off and reduced motion
- **User task:** Present without animations, for performance or accessibility.
- **Behavior:** Set Up Show › Show without animation turns off all animations for the show (DCK-SHW-002). The product also honors the operating system's "reduce motion" preference by replacing movement with fades [product decision] (XCT-ACC-003).
- **UI location:** Slide Show › Set Up Slide Show.
- **Inputs/outputs:** Show setting.
- **Edge cases:** none
- **OOXML mapping:** `p:showPr/@showAnimation` (presentation properties part).
- **Tier:** V1
- **Depends on:** DCK-ANI-001, XCT-ACC-003

## Sources
- https://support.microsoft.com/en-us/office/add-change-or-remove-transitions-between-slides-3f8244bf-f893-4efd-a7eb-3a4845c9c971
- https://support.microsoft.com/en-us/powerpoint/set-the-timing-and-speed-of-a-transition
- https://support.microsoft.com/en-gb/powerpoint/the-difference-between-animations-and-transitions
- https://support.microsoft.com/en-us/office/use-the-morph-transition-in-powerpoint-for-android-63633bfd-071d-41ef-bb97-d5ce7293f375
- https://support.microsoft.com/en-us/office/animate-text-or-objects-305a1c94-83b1-4778-8df5-fcf7a9b7b7c6
- https://support.microsoft.com/en-us/powerpoint/change-remove-or-turn-off-animation-effects-in-powerpoint
- https://support.microsoft.com/en-us/powerpoint/apply-multiple-animation-effects-to-one-object
- https://support.microsoft.com/en-us/powerpoint/add-a-motion-path-animation-effect
- https://support.microsoft.com/en-us/powerpoint/set-the-start-time-and-speed-of-an-animation-effect
- https://support.microsoft.com/en-us/office/trigger-an-animation-effect-651726d6-9454-4bfd-b8e5-11d84767a6da
- https://support.microsoft.com/en-us/office/animate-or-make-words-appear-one-line-at-a-time-cfb5ebdc-90cf-4324-8933-874c7c840175
- https://support.microsoft.com/en-gb/powerpoint/create-an-on-screen-timer
- https://support.microsoft.com/en-us/powerpoint/add-bookmarks-to-points-of-interest-in-audio-and-video-clips
- https://support.microsoft.com/en-gb/office/video-animate-charts-and-smartart-0d713521-23c2-46aa-9824-2811297baad7
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.transition
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.transitionspeedvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.timing
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.timenodelist
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.commontimenode
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.timenodepresetclassvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.timenodevalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.buildlist
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.buildparagraph
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.paragraphbuildvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.buildgraphics
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.animatemotion
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.triggereventvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.soundaction
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.slide
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.shape
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2010.powerpoint.mediabookmarklist
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.condition
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.iterate
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.animateeffect
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.fadetransition
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.startsoundaction
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.showproperties
- https://support.microsoft.com/en-us/office/use-keyboard-shortcuts-to-create-powerpoint-presentations-ebb3d20e-dcd4-444f-a38e-bb5c5ed180f4
