---
id: DCK-OBJ
title: Deck text, shapes, pictures and media
app: deck
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/30_deck/301_slides-and-layouts.md, kb/30_deck/302_masters-themes.md, kb/30_deck/304_tables-charts.md, kb/30_deck/305_transitions-animations.md, kb/20_page/205_images-shapes.md]
sources_count: 44
---

# Deck text, shapes, pictures and media

Everything on a slide is an object in the slide's shape tree: placeholders, text boxes, shapes, connectors, pictures, groups, tables, charts and media. Objects are positioned absolutely on the slide, with no text flow between them. Page uses the same DrawingML model (`kb/20_page/205_images-shapes.md`). Shared behaviors there — picture crop, corrections, styles, alt text, shape gallery, WordArt and grouping — apply to Deck as well and are referenced here rather than repeated.

**Planner note:**
- Text inside shapes uses the DrawingML text model: paragraphs with levels 1–9, bullets defined per paragraph or inherited from master text styles, and AutoFit (DCK-SLD-006).
- Media playback (audio and video) requires bundling or using platform codecs, which is a licensing and stack question for the open-questions list.

### DCK-OBJ-001 — Text in placeholders and text boxes
- **User task:** Type and edit slide text.
- **Behavior:**
  - Click a placeholder, or Insert › Text Box (click or drag), and type. Enter starts a new paragraph; Shift+Enter inserts a line break.
  - Tab and Shift+Tab, or Increase/Decrease List Level, change the paragraph level (1–9). Each level takes its formatting from the master's text styles.
  - Ctrl+Enter moves to the next placeholder, and inserts a new slide after the last placeholder (DCK-SLD-002).
  - Character formatting is the same as in Page (PAG-TXT-007…011): font, size, bold, italic, underline, strikethrough, character spacing, case, color, highlight.
- **UI location:** Slide canvas; Home › Font, Paragraph.
- **Inputs/outputs:** Text body of a shape.
- **Edge cases:** Text in a placeholder inherits from the layout and master. Text in a text box inherits from the master's "other" style [UNVERIFIED rule].
- **OOXML mapping:** `p:sp` › `p:txBody` (`a:bodyPr`, `a:lstStyle`, `a:p` › `a:pPr` (`@lvl`, `@marL`, `@indent`, `@algn`) › `a:r` › `a:rPr` (`@sz`, `@b`, `@i`, `@u`, `@strike`, `@spc`, `@cap`, `@baseline`, `@lang`) and `a:t`).
- **Tier:** MVP
- **Depends on:** DCK-SLD-004, PAG-TXT-007

### DCK-OBJ-002 — Paragraph alignment, spacing and indentation
- **User task:** Lay out slide text cleanly.
- **Behavior:** The Paragraph dialog offers:
  - Alignment: Left, Center, Right, Justified, Distributed.
  - Indentation: "before text", plus Special (first line or hanging) with its amount.
  - Spacing: Before and After in points; line spacing Single, 1.5 Lines, Double, Exactly (0–1584 points) or Multiple.
  - Tabs.

  Align Text sets the vertical position in the shape: top, middle or bottom.
- **UI location:** Home › Paragraph; Paragraph dialog.
- **Inputs/outputs:** Paragraph properties.
- **Edge cases:** AutoFit may reduce line spacing (DCK-SLD-006).
- **OOXML mapping:** `a:pPr` (`@algn` l | ctr | r | just | dist | thaiDist | justLow, `@marL`, `@indent`), `a:lnSpc`/`a:spcBef`/`a:spcAft` with `a:spcPct` or `a:spcPts`; `a:bodyPr/@anchor` t | ctr | b.
- **Tier:** MVP
- **Depends on:** DCK-OBJ-001

### DCK-OBJ-003 — Bullets and numbering on slides
- **User task:** Make bulleted and numbered lists.
- **Behavior:** The Bullets and Numbering buttons turn bullets or numbers on and off for the selected paragraphs. The Bullets and Numbering dialog sets the bullet character (from a font or a picture), size relative to text, color, and the number style with its start value. Bullet indents can be adjusted on the ruler.
- **UI location:** Home › Paragraph › Bullets, Numbering.
- **Inputs/outputs:** Paragraph bullet properties.
- **Edge cases:** Numbering restarts per text body [UNVERIFIED]. Picture bullets need the image part.
- **OOXML mapping:** `a:pPr` › `a:buChar` (`@char`), `a:buFont`, `a:buAutoNum` (`@type` such as arabicPeriod, alphaLcParenR, romanUcPeriod…, `@startAt`), `a:buBlip`, `a:buSzPct`, `a:buClr`, `a:buNone` [UNVERIFIED names for the last four].
- **Tier:** MVP
- **Depends on:** DCK-OBJ-002

### DCK-OBJ-004 — Text box options: direction, margins, wrap, columns
- **User task:** Control how text sits inside a shape.
- **Behavior:** Format Shape › Text Options › Text Box sets:
  - Vertical alignment.
  - Text direction: horizontal, rotate 90° or 270°, or stacked.
  - Autofit: do not autofit, shrink text on overflow, or resize shape to fit text.
  - Left, right, top and bottom internal margins.
  - Wrap text in shape.
  - Columns: number and spacing.
- **UI location:** Format Shape pane › Text Options; Home › Paragraph › Text Direction, Align Text, Columns.
- **Inputs/outputs:** Body properties.
- **Edge cases:** Columns are unavailable for table cells.
- **OOXML mapping:** `a:bodyPr` (`@vert` horz | vert | vert270 | wordArtVert | eaVert …, `@lIns`, `@tIns`, `@rIns`, `@bIns`, `@wrap`, `@numCol`, `@spcCol`, `@anchor`; children `a:normAutofit` | `a:spAutoFit` | `a:noAutofit`).
- **Tier:** V1
- **Depends on:** DCK-OBJ-001

### DCK-OBJ-005 — Shapes, freeforms and edit points
- **User task:** Draw diagrams on slides.
- **Behavior:** The shared shape gallery (PAG-IMG-012) applies. Freeform: Shape draws straight and curved segments; Freeform: Scribble draws by hand. Edit Points edits vertices; Ctrl+click on the outline adds a point. Shapes accept text, which rotates with them.
- **UI location:** Insert › Illustrations › Shapes; Shape Format › Edit Shape.
- **Inputs/outputs:** Shapes with preset or custom geometry.
- **Edge cases:** Edit points are easier on shapes without fill. The shape gallery and Edit Points are shared with Page (PAG-IMG-012, V1 in Page); Deck needs them at MVP.
- **OOXML mapping:** `p:sp` › `p:spPr` (`a:prstGeom` or `a:custGeom`); connectors `p:cxnSp`.
- **Tier:** MVP
- **Depends on:** DCK-SLD-001, DCK-OBJ-001

### DCK-OBJ-006 — Merge shapes
- **User task:** Build custom shapes from simple ones.
- **Behavior:** Select two or more shapes (Ctrl+click), then Shape Format › Merge Shapes:
  - Union: one outline with no inner borders.
  - Combine: one shape with a gap where the shapes overlap.
  - Fragment: one shape split into pieces along the inner borders.
  - Intersect: only the overlapping area.
  - Subtract: the first shape minus the overlap.

  The first shape selected determines the formatting of the result.
- **UI location:** Shape Format › Insert Shapes › Merge Shapes.
- **Inputs/outputs:** A new custom-geometry shape.
- **Edge cases:** Text in merged shapes is kept from the first shape [UNVERIFIED].
- **OOXML mapping:** Result stored as `a:custGeom`.
- **Tier:** V2
- **Depends on:** DCK-OBJ-005

### DCK-OBJ-007 — Shape and picture formatting
- **User task:** Style objects on slides.
- **Behavior:** Same as Page: shape fill, outline, effects and styles (PAG-IMG-013); picture crop (PAG-IMG-006), styles and effects (PAG-IMG-010), and corrections (PAG-IMG-007). The Format Shape pane holds all fill, line, effect, size, position and text settings.
- **UI location:** Shape Format and Picture Format tabs; Format pane (Ctrl+1 [UNVERIFIED for Deck]).
- **Inputs/outputs:** Shape properties.
- **Edge cases:** Theme-based styles follow theme changes (DCK-MST-004). Formatting tools are shared with Page (PAG-IMG-013, V1 in Page); Deck needs them at MVP.
- **OOXML mapping:** `p:spPr`, `p:style`; `p:pic` › `p:blipFill`, `p:spPr`.
- **Tier:** MVP
- **Depends on:** DCK-OBJ-005, DCK-MST-004

### DCK-OBJ-008 — Insert pictures
- **User task:** Add images to slides.
- **Behavior:** Insert › Pictures › This Device; drag and drop; paste; the picture icon in content placeholders. Stock images, online pictures and icons are OUT (PAG-IMG-002). Pictures placed into picture placeholders are cropped to fill them.
- **UI location:** Insert › Images › Pictures.
- **Inputs/outputs:** Picture object plus image part.
- **Edge cases:** SVG pictures carry a PNG fallback [UNVERIFIED mechanism].
- **OOXML mapping:** `p:pic` › `p:blipFill/a:blip/@r:embed` → `ppt/media/imageN.*` [UNVERIFIED path].
- **Tier:** MVP
- **Depends on:** PAG-IMG-001

### DCK-OBJ-009 — Arrange: align, distribute, order, group, rotate
- **User task:** Line objects up and organize them.
- **Behavior:**
  - Align (left, center, right, top, middle, bottom) and Distribute horizontally or vertically, relative to the slide or the selected objects.
  - Bring forward and send backward (or to front and to back).
  - Group (Ctrl+G), Ungroup (Ctrl+Shift+G), Regroup.
  - Rotate and flip, with the rotation handle and exact degrees.
  - The Selection pane (Alt+F10) reorders, renames, shows and hides objects.
  - Placeholder text cannot be grouped with other objects.
- **UI location:** Shape Format › Arrange; Home › Drawing › Arrange; Home › Editing › Select › Selection Pane.
- **Inputs/outputs:** Positions, z-order, groups.
- **Edge cases:** Objects inside a group reorder only within the group.
- **OOXML mapping:** Shape-tree order (z-order); `p:grpSp` (`p:grpSpPr/a:xfrm` with `a:chOff`/`a:chExt`); `a:xfrm` (`@rot`, `@flipH`, `@flipV`).
- **Tier:** MVP
- **Depends on:** DCK-OBJ-005

### DCK-OBJ-010 — Gridlines, guides and Smart Guides
- **User task:** Place objects precisely.
- **Behavior:** View › Show offers Gridlines and Guides. Shift+F9 toggles the grid and Alt+F9 the guides. Grid and Guides settings: snap objects to grid, grid spacing, display smart guides. Smart Guides appear while dragging to show alignment with other objects and the slide center. Guides can be added and dragged; master guides are locked in Normal view [UNVERIFIED].
- **UI location:** View › Show; Grid and Guides dialog.
- **Inputs/outputs:** View settings and guides.
- **Edge cases:** Guides are not shown in Slide Show.
- **OOXML mapping:** `ppt/viewProps.xml` grid and guide settings (`p:gridSpacing`, `p:guideLst`) [UNVERIFIED].
- **Tier:** V1
- **Depends on:** DCK-OBJ-009

### DCK-OBJ-011 — Alt text and reading order
- **User task:** Make slides accessible.
- **Behavior:** Alt text works as in PAG-IMG-011, including "Mark as decorative". The Reading Order pane lists objects in screen-reader order and lets the user reorder them. The accessibility checker flags reading order that does not match the spatial layout (XCT-ACC-006).
- **UI location:** Review › Check Accessibility › Reading Order pane; Alt Text pane.
- **Inputs/outputs:** Alt text; shape-tree order.
- **Edge cases:** Reading order follows the shape tree, so it is tied to z-order. Changing one changes the other [UNVERIFIED for the reference].
- **OOXML mapping:** `p:cNvPr` (`@descr`, `@title`); shape-tree order.
- **Tier:** V1
- **Depends on:** PAG-IMG-011, XCT-ACC-006

### DCK-OBJ-012 — Insert video from file
- **User task:** Play a video during the talk.
- **Behavior:**
  - Insert › Video › This Device embeds a video (the default) or links to it ("Link to File").
  - Recommended format: MP4 with H.264 video and AAC audio.
  - Playback tab options:
    - Start: In Click Sequence (default), Automatically, or When Clicked On.
    - Play Full Screen [UNVERIFIED label], Hide While Not Playing, Loop until Stopped, Rewind after Playing.
    - Volume and fade in/out.
  - A poster frame can be set. Embedded captions and multiple audio tracks are played when present.
- **UI location:** Insert › Media › Video; Video Format and Playback tabs.
- **Inputs/outputs:** Video object plus a media part or link.
- **Edge cases:**
  - Linked videos can break when files move; copying the video next to the presentation is advised.
  - Formats the platform cannot decode show the poster frame and a "cannot play" message.
  - Online videos (YouTube and others) are OUT (DCK-OBJ-016).
- **OOXML mapping:** `p:pic` with `p:nvPr` › `a:videoFile` (`@r:link`) and `p14:media` (`@r:embed` or `@r:link`) extension; playback in `p:timing` (`p:video`/`p:cMediaNode`) [UNVERIFIED element names].
- **Tier:** V1
- **Depends on:** DCK-OBJ-008, DCK-ANI-001

### DCK-OBJ-013 — Insert and record audio
- **User task:** Add music, sounds or narration to slides.
- **Behavior:**
  - Insert › Audio › Audio on My PC, or Record Audio (needs a microphone).
  - Playback options: start in click sequence or automatically; Play Across Slides; Loop until Stopped; Hide During Show; Rewind after Playing; volume; fade in and fade out. Play in Background sets automatic start, play across slides, loop and hide all at once.
  - The audio icon can be formatted like a picture.
- **UI location:** Insert › Media › Audio; Playback tab.
- **Inputs/outputs:** Audio object plus a media part.
- **Edge cases:** A trimmed clip that plays across slides plays only the trimmed range [UNVERIFIED for current behavior].
- **OOXML mapping:** `p:pic` with `a:audioFile` (`@r:link`) and `p14:media`; timing nodes `p:audio` [UNVERIFIED].
- **Tier:** V1
- **Depends on:** DCK-OBJ-012

### DCK-OBJ-014 — Trim media and bookmarks
- **User task:** Play only part of a clip, or mark points in it.
- **Behavior:** Trim Audio and Trim Video set start and end times by dragging markers or typing times, with frame stepping for video. Add Bookmark marks points that can trigger animations or be jumped to during the show.
- **UI location:** Playback tab › Editing › Trim; Playback › Bookmarks.
- **Inputs/outputs:** Trim range; bookmark list.
- **Edge cases:** Trimming is non-destructive; the full media stays in the file unless compressed.
- **OOXML mapping:** `p14:media` › `p14:trim` (`@st`, `@end`), `p14:bmkLst/p14:bmk`.
- **Tier:** V2
- **Depends on:** DCK-OBJ-012

### DCK-OBJ-015 — Compress media and pictures; embed fonts
- **User task:** Keep presentations small and portable.
- **Behavior:**
  - Compress Pictures and file-wide image settings work as in PAG-IMG-008.
  - Compress Media (the reference offers quality presets) is V2.
  - File › Options › Save offers "Embed fonts in the file", with "Embed only the characters used in the presentation" or "Embed all characters (best for editing by other people)" and "Do not embed common system fonts". It respects each font's embedding permissions: not embeddable, preview/print, editable, installable (XCT-FNT-004).
- **UI location:** Picture Format › Compress Pictures; Settings › Save (embed fonts).
- **Inputs/outputs:** Re-encoded media; embedded font parts.
- **Edge cases:** Some TrueType fonts cannot be embedded. Fonts embedded as "characters used only" restrict editing on other machines.
- **OOXML mapping:** `p:presentation` (`@embedTrueTypeFonts`, `@saveSubsetFonts`) › `p:embeddedFontLst/p:embeddedFont`.
- **Tier:** V1
- **Depends on:** PAG-IMG-008, XCT-FNT-004

### DCK-OBJ-016 — Online video, icons, stock media, screen recording, cameo
- **User task:** Bring in web media or capture the screen or camera.
- **Behavior:** Not supported:
  - Online video from YouTube and other sites.
  - Icons and stock media libraries.
  - Screen Recording, which records the screen with audio and pointer.
  - Cameo, a live camera feed.
  - Photo Album creation [UNVERIFIED availability].

  Received objects of these kinds keep their stored images and data.
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** none
- **OOXML mapping:** Preserved as stored.
- **Tier:** OUT (online services or licensed libraries, or capture devices and OS-specific recording, which are outside the lightweight offline scope)
- **Depends on:** DCK-OBJ-008

## Sources
- https://support.microsoft.com/en-us/office/graphics-visuals/format-text-effects-text-box-pane
- https://support.microsoft.com/en-us/powerpoint/create-columns-of-text-in-a-text-box-or-shape
- https://support.microsoft.com/en-us/office/change-text-alignment-indentation-and-spacing-in-powerpoint-36df6486-0118-4e95-b9bd-835eb047ac88
- https://support.microsoft.com/en-us/powerpoint/training/set-text-direction-and-position-in-a-shape-or-text-box-in-powerpoint
- https://support.microsoft.com/en-us/office/add-text-bullets-and-sub-bullets-152f4879-775e-47d0-81c9-4eee39171b2a
- https://support.microsoft.com/en-us/office/adjust-the-indent-in-a-bulleted-or-numbered-list-on-the-ruler-8ee53443-2bb7-4d55-95c9-620b2160b8b8
- https://support.microsoft.com/en-us/powerpoint/add-shapes
- https://support.microsoft.com/en-us/powerpoint/draw-a-picture-by-combining-and-merging-shapes
- https://support.microsoft.com/en-us/office/draw-or-edit-a-freeform-shape-44d7bb9d-c05c-4e1c-a486-e35fc322299b
- https://support.microsoft.com/en-us/office/align-or-arrange-objects-bfd91078-2078-4b35-8672-f6270690b3b8
- https://support.microsoft.com/en-us/powerpoint/use-the-selection-pane-to-manage-objects-in-documents
- https://support.microsoft.com/en-us/office/graphics-visuals/group-or-ungroup-shapes-pictures-or-other-objects
- https://support.microsoft.com/en-us/office/graphics-visuals/rotate-or-flip-a-text-box-shape-wordart-or-picture
- https://support.microsoft.com/en-us/powerpoint/make-slides-easier-to-read-by-using-the-reading-order-pane
- https://support.microsoft.com/en-us/office/keyboard-shortcuts-for-working-with-shapes-text-boxes-and-wordart
- https://support.microsoft.com/en-us/powerpoint/insert-images-icons-and-more-in-microsoft-365
- https://support.microsoft.com/en-us/powerpoint/insert-icons-in-microsoft-365
- https://support.microsoft.com/en-us/powerpoint/reduce-the-file-size-of-your-powerpoint-presentations
- https://support.microsoft.com/en-us/office/embed-fonts-in-documents-or-presentations-cb3982aa-ea76-4323-b008-86670f222dbc
- https://support.microsoft.com/en-gb/office/insert-and-play-a-video-file-from-your-computer-f3fcbd3e-5f86-4320-8aea-31bff480ed02
- https://support.microsoft.com/en-us/powerpoint/trim-a-video-music-clip-or-sound-clip-in-powerpoint
- https://support.microsoft.com/en-us/office/add-or-delete-audio-in-your-powerpoint-presentation-c3b2a9fd-2547-41d9-9182-3dfaa58f1316
- https://support.microsoft.com/en-us/powerpoint/play-music-or-other-sounds-automatically-when-a-slide-appears
- https://support.microsoft.com/en-us/powerpoint/add-bookmarks-to-points-of-interest-in-audio-and-video-clips
- https://support.microsoft.com/en-us/powerpoint/training/record-your-screen-in-powerpoint
- https://support.microsoft.com/en-gb/powerpoint/training/insert-a-video-from-youtube-or-another-site
- https://support.microsoft.com/en-us/office/use-keyboard-shortcuts-to-create-powerpoint-presentations-ebb3d20e-dcd4-444f-a38e-bb5c5ed180f4
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.shape
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.picture
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.groupshape
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.textbody
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.runproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.paragraphproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.characterbullet
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.autonumberedbullet
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.textautonumberschemevalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.textalignmenttypevalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.textverticalvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.videofromfile
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.audiofromfile
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2010.powerpoint.media
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2010.powerpoint.mediatrim
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2010.powerpoint.mediabookmarklist
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.embeddedfontlist
