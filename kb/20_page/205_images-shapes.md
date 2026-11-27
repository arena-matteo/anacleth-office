---
id: PAG-IMG
title: Page images, shapes and other objects
app: page
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/20_page/203_page-layout-sections.md, kb/20_page/207_references.md, kb/30_deck/303_text-shapes-images.md, kb/10_grid/16_charts.md, kb/40_cross-cutting.md]
sources_count: 44
---

# Page images, shapes and other objects

Objects in Page are either **inline**, positioned like a character in a line of text, or **floating**. A floating object is anchored to a paragraph and positioned relative to the page, margin, column, paragraph, line or character, and body text wraps around it according to its wrapping style. Shapes, text boxes, pictures, groups and charts share one drawing model (DrawingML). Deck uses the same model (`kb/30_deck/303_text-shapes-images.md`), so the object-editing features should be shared.

**Planner note:** text wrapping around floating objects (square, tight and through, including wrap polygons) interacts with line breaking. It must be part of the text layout engine, not drawn afterwards. Older files store objects in VML, often inside `mc:AlternateContent` with a DrawingML alternative. Reading VML-only content is a fidelity question for the open-questions list.

### PAG-IMG-001 — Insert pictures from the device
- **User task:** Add a photo or illustration to a document.
- **Behavior:** Insert › Pictures › This Device opens a file chooser. The picture is inserted inline at the insertion point, scaled to fit the text column. Paste and drag-and-drop also insert pictures (XCT-CLP-006). Supported formats include at least PNG, JPEG, GIF, BMP, TIFF and SVG; EMF/WMF display is a fidelity question [UNVERIFIED reference format list].
- **UI location:** Insert › Illustrations › Pictures.
- **Inputs/outputs:** An image part plus an inline drawing.
- **Edge cases:** Large images are stored at full resolution unless compressed (PAG-IMG-008). SVG pictures carry a PNG fallback in files for older readers [UNVERIFIED mechanism].
- **OOXML mapping:** `w:r/w:drawing/wp:inline` (`wp:extent` `@cx`/`@cy` in EMU, `wp:docPr`) › `a:graphic/a:graphicData/pic:pic` › `pic:blipFill/a:blip/@r:embed` → `word/media/imageN.*`.
- **Tier:** MVP
- **Depends on:** PAG-TXT-001, XCT-CLP-006

### PAG-IMG-002 — Online pictures, stock images, icons and 3-D models
- **User task:** Search libraries for images.
- **Behavior:** Not supported. The reference offers Stock Images, Online Pictures, Icons and 3-D Models from online services or downloadable libraries. Such objects in received files are displayed from their stored images and preserved.
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** Received 3-D models show their stored fallback image [UNVERIFIED that a fallback is always present].
- **OOXML mapping:** Preserved as stored.
- **Tier:** OUT (requires online services or licensed content libraries; violates the offline constraint)
- **Depends on:** PAG-IMG-001

### PAG-IMG-003 — Layout options: text wrapping
- **User task:** Place a picture so that text flows around it the right way.
- **Behavior:** The Layout Options button beside a selected object, and Wrap Text on the Format tab, offer these wrapping styles:
  - In Line with Text: the object behaves like a character.
  - Square: text wraps around the object's bounding box.
  - Tight: text wraps closely around the object's wrap outline.
  - Through: like Tight, but text also fills concave areas.
  - Top and Bottom: no text beside the object.
  - Behind Text and In Front of Text: the object is on a separate layer and does not affect text.

  Each floating object either moves with its paragraph ("Move with text") or keeps its page position ("Fix position on page").
- **UI location:** Layout Options button; Picture/Shape Format › Arrange › Wrap Text.
- **Inputs/outputs:** Wrapping and positioning properties.
- **Edge cases:** Tight around a rectangle looks like Square. Grouping, aligning and multi-selection require floating objects.
- **OOXML mapping:** `wp:anchor` (`@behindDoc`, `@allowOverlap`, `@locked`, `@layoutInCell`, `@relativeHeight`, `@distT`/`@distB`/`@distL`/`@distR`) with one of `wp:wrapNone`, `wp:wrapSquare`, `wp:wrapTight`, `wp:wrapThrough`, `wp:wrapTopAndBottom` (`@wrapText` for which sides); inline objects use `wp:inline`.
- **Tier:** MVP
- **Depends on:** PAG-IMG-001

### PAG-IMG-004 — Position, size and anchors (Layout dialog)
- **User task:** Place an object precisely.
- **Behavior:** The Layout dialog ("See more" from Layout Options) has three tabs:
  - Position. Horizontal: alignment relative to a reference, book layout, absolute position, or relative position in percent. Vertical: the same choices. Options: move object with text, lock anchor, allow overlap, layout in table cell.
  - Text Wrapping. Style, wrap sides, and distance from text.
  - Size. Height and width (absolute or relative), rotation, scale, lock aspect ratio, and original size.

  Horizontal references: page, margin, column, character, left/right/inside/outside margin. Vertical references: page, margin, paragraph, line, top/bottom/inside/outside margin. A floating object shows an anchor icon at its paragraph, and the anchor can be dragged.
- **UI location:** Layout Options › See more; Format › Position › More Layout Options; Format › Size launcher.
- **Inputs/outputs:** Positioning properties.
- **Edge cases:** Position options are disabled for inline objects. A locked anchor stays with its paragraph when the object is dragged.
- **OOXML mapping:** `wp:positionH`/`wp:positionV` (`@relativeFrom` page | margin | column | character | leftMargin | rightMargin | insideMargin | outsideMargin; page | margin | paragraph | line | topMargin | bottomMargin | insideMargin | outsideMargin) with `wp:align` or `wp:posOffset`; `wp14:pctPosHOffset` [UNVERIFIED name]; `wp:extent`.
- **Tier:** V1
- **Depends on:** PAG-IMG-003

### PAG-IMG-005 — Resize, rotate and flip
- **User task:** Make an object bigger, smaller or turned.
- **Behavior:** Corner handles resize the object proportionally for pictures (Shift for shapes), side handles stretch it, and the rotation handle rotates it (Shift snaps to 15° steps [UNVERIFIED]). Rotate offers Rotate Right 90°, Rotate Left 90°, Flip Vertical and Flip Horizontal. The Size group has exact height and width fields.
- **UI location:** Object handles; Format › Arrange › Rotate; Format › Size.
- **Inputs/outputs:** Size and transform.
- **Edge cases:** Rotated inline pictures take their unrotated box in the line [UNVERIFIED].
- **OOXML mapping:** `wp:extent`; `a:xfrm` (`@rot`, `@flipH`, `@flipV`, `a:off`, `a:ext`) in `pic:spPr` or `wps:spPr`.
- **Tier:** MVP
- **Depends on:** PAG-IMG-001

### PAG-IMG-006 — Crop pictures
- **User task:** Trim parts of a picture.
- **Behavior:**
  - Crop shows black crop handles. Drag a side handle inward to trim one side, or a corner handle to trim two adjacent sides; drag outward to add margin.
  - Crop also offers Crop to Shape, Aspect Ratio (preset ratios), Fill and Fit.
  - Cropped areas stay in the file unless they are deleted by compression (PAG-IMG-008). Users should be told that cropped content may still be visible to others.
- **UI location:** Picture Format › Size › Crop.
- **Inputs/outputs:** Crop rectangle; geometry.
- **Edge cases:** Cropping to a shape replaces the picture's geometry with the shape's.
- **OOXML mapping:** `pic:blipFill/a:srcRect` (`@l`, `@t`, `@r`, `@b` in thousandths of a percent); `a:stretch/a:fillRect`; `a:prstGeom` for crop to shape.
- **Tier:** V1
- **Depends on:** PAG-IMG-005

### PAG-IMG-007 — Picture corrections and color
- **User task:** Fix brightness, contrast or color.
- **Behavior:** Corrections offers sharpen/soften and brightness/contrast presets plus options. Color offers saturation, tone, recolor presets and Set Transparent Color. Transparency sets overall opacity. Reset Picture reverts all adjustments. Live preview on hover.
- **UI location:** Picture Format › Adjust.
- **Inputs/outputs:** Non-destructive picture adjustments.
- **Edge cases:** Adjustments are stored as rendering instructions, not baked pixels.
- **OOXML mapping:** `a:blip` children (`a:lum`, `a:duotone`, `a:clrChange`, `a:alphaModFix`, `a:grayscl`…) and `a14:imgProps` extensions [UNVERIFIED names].
- **Tier:** V2
- **Depends on:** PAG-IMG-001

### PAG-IMG-008 — Compress pictures
- **User task:** Make a document smaller.
- **Behavior:** Compress Pictures applies to the selected picture or all pictures, sets a target resolution from a list (high fidelity down to e-mail quality), and optionally deletes cropped areas. A document setting sets the default resolution for inserted pictures (the reference default is 220 ppi) or turns compression off. Deleted cropped areas cannot be restored.
- **UI location:** Picture Format › Adjust › Compress Pictures; Settings › Advanced › Image Size and Quality [UNVERIFIED location].
- **Inputs/outputs:** Re-encoded image parts.
- **Edge cases:** Compression applied before artistic effects loses detail (the reference advises compressing first).
- **OOXML mapping:** Image parts rewritten; `w:settings` › `w:doNotAutoCompressPictures` [UNVERIFIED].
- **Tier:** V2
- **Depends on:** PAG-IMG-006

### PAG-IMG-009 — Artistic effects and background removal
- **User task:** Stylize a photo or remove its background.
- **Behavior:** Not supported for editing. The reference's artistic effects (one at a time, such as sketch or painting looks) and Remove Background are image-processing features. Received pictures with such effects show their stored result and are preserved.
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** If only the original image plus an effect instruction is stored, the original is shown without the effect [UNVERIFIED storage].
- **OOXML mapping:** `a14:imgEffect` extensions preserved [UNVERIFIED].
- **Tier:** OUT (heavy image-processing algorithms with little document value; preservation covers interoperability)
- **Depends on:** PAG-IMG-007

### PAG-IMG-010 — Picture styles and effects
- **User task:** Give pictures frames, shadows or reflections.
- **Behavior:** Picture Styles is a gallery of preset frames, shadows and shapes, with the product's own designs. Picture Border sets the outline color, weight and dashes. Picture Effects: Shadow, Reflection, Glow, Soft Edges, Bevel and 3-D Rotation.
- **UI location:** Picture Format › Picture Styles.
- **Inputs/outputs:** Shape properties.
- **Edge cases:** 3-D rotation rendering is approximate; the stored values are preserved.
- **OOXML mapping:** `pic:spPr` (`a:ln`, `a:effectLst` with `a:outerShdw`, `a:reflection`, `a:glow`, `a:softEdge`; `a:scene3d`, `a:sp3d`).
- **Tier:** V2
- **Depends on:** PAG-IMG-001

### PAG-IMG-011 — Alternative text
- **User task:** Describe images for screen-reader users.
- **Behavior:** Alt Text pane: a description field and "Mark as decorative", which disables the description. Automatic alt-text generation is not supported (it needs an online or AI service).
- **UI location:** Right-click › View Alt Text; Picture Format › Accessibility › Alt Text.
- **Inputs/outputs:** Description and decorative flag.
- **Edge cases:** Exported tagged PDF uses the alt text (XCT-PDF-004).
- **OOXML mapping:** `wp:docPr` (`@descr`, `@title`); decorative flag in an `a16`/`adec` extension [UNVERIFIED name].
- **Tier:** V1
- **Depends on:** XCT-ACC-005, PAG-IMG-001

### PAG-IMG-012 — Shapes
- **User task:** Draw arrows, boxes, callouts and diagrams.
- **Behavior:** Insert › Shapes provides a gallery of preset shapes in categories such as lines, rectangles, basic shapes, block arrows, equation shapes, flowchart, stars and banners, and callouts. Click and drag to draw; Shift constrains proportions (perfect square or circle). Shapes can hold text (Add Text, or just start typing); the text rotates and flips with the shape. Change Shape swaps the geometry; Edit Points edits freeform geometry; connectors join shapes.
- **UI location:** Insert › Illustrations › Shapes; Shape Format tab.
- **Inputs/outputs:** Shape objects.
- **Edge cases:** New shapes default to "In Front of Text" wrapping [UNVERIFIED default].
- **OOXML mapping:** `wp:anchor` › `a:graphicData` › `wps:wsp` (`wps:spPr` with `a:prstGeom`/`a:custGeom`, `wps:txbx/w:txbxContent`, `wps:bodyPr`).
- **Tier:** V1
- **Depends on:** PAG-IMG-003

### PAG-IMG-013 — Shape formatting and styles
- **User task:** Color and style shapes.
- **Behavior:** Shape Styles gallery (theme-based, with the product's own presets), Shape Fill (color, picture, gradient, texture), Shape Outline (color, weight, dashes, arrows) and Shape Effects (shadow, reflection, glow, soft edges, bevel, 3-D rotation). The Format Shape pane gives full control.
- **UI location:** Shape Format › Shape Styles; Format Shape pane.
- **Inputs/outputs:** Shape properties.
- **Edge cases:** Theme-based fills follow theme changes (PAG-STY-012).
- **OOXML mapping:** `wps:spPr` (`a:solidFill`, `a:gradFill`, `a:blipFill`, `a:pattFill`, `a:ln`, `a:effectLst`); `wps:style` (theme references).
- **Tier:** V1
- **Depends on:** PAG-IMG-012

### PAG-IMG-014 — Text boxes
- **User task:** Place text independently of the main flow (sidebars, pull quotes).
- **Behavior:** Insert › Text Box offers a gallery of the product's own designs and Draw Text Box. Text inside has horizontal alignment, vertical alignment (top, middle, bottom), internal margins (left, right, top, bottom), "Resize shape to fit text" and "Wrap text in shape". Text direction can be rotated. Linking text boxes so that text flows from one to the next is V2.
- **UI location:** Insert › Text › Text Box; Format Shape › Text Box.
- **Inputs/outputs:** Shape with text content.
- **Edge cases:** Text that overflows a fixed-size box is clipped. Footnotes and comments inside text boxes have restrictions [UNVERIFIED].
- **OOXML mapping:** `wps:wsp` with `wps:txbx/w:txbxContent`; `wps:bodyPr` (`@lIns`, `@tIns`, `@rIns`, `@bIns`, `@anchor`, `@vert`, `@wrap`; child `a:spAutoFit` [UNVERIFIED child name]); linked boxes via `wps:linkedTxbx`.
- **Tier:** V1
- **Depends on:** PAG-IMG-012

### PAG-IMG-015 — Group, align, order and the Selection pane
- **User task:** Arrange several objects together.
- **Behavior:**
  - Ctrl+click selects several floating objects. Group, Ungroup and Regroup combine them so that they move, resize and rotate as one.
  - Align: Left, Center, Right, Top, Middle, Bottom, Distribute Horizontally and Distribute Vertically, relative to the page, the margin or the selected objects. Alignment guides appear while dragging.
  - Bring Forward/Send Backward (to front, to back, in front of or behind text) changes stacking.
  - The Selection pane (Alt+F10) lists objects; it can rename, show/hide and reorder them, and group items reorder within their group. Inline objects are listed but cannot be reordered or hidden.
- **UI location:** Format › Arrange; Home › Editing › Select › Selection Pane.
- **Inputs/outputs:** Groups, alignment, z-order.
- **Edge cases:** Inline objects cannot be grouped or aligned; their wrapping must be changed first.
- **OOXML mapping:** `wpg:wgp` groups (inside `wp:anchor`); `wp:anchor/@relativeHeight` (z-order); `wp:docPr/@name`, `@hidden`.
- **Tier:** V1
- **Depends on:** PAG-IMG-003

### PAG-IMG-016 — WordArt
- **User task:** Create decorative text.
- **Behavior:** Insert › WordArt creates a text box with preset text styles (the product's own designs). Text Fill, Text Outline and Text Effects style the characters, and Transform warps the text along a path. Existing selected text can be converted to WordArt.
- **UI location:** Insert › Text › WordArt; Shape Format › WordArt Styles.
- **Inputs/outputs:** Shape with styled text.
- **Edge cases:** Shape styles change the box, not the letters; WordArt styles change the letters.
- **OOXML mapping:** `wps:wsp` with text runs carrying `w14:textFill`/`w14:textOutline` [UNVERIFIED names]; `wps:bodyPr/a:prstTxWarp`.
- **Tier:** V2
- **Depends on:** PAG-IMG-014, PAG-TXT-015

### PAG-IMG-017 — SmartArt graphics
- **User task:** Turn a list into a diagram (process, cycle, hierarchy).
- **Behavior:** Creating and editing SmartArt is not supported. Received SmartArt is shown from its stored drawing and preserved; editing its text in place is a possible later extension.
- **UI location:** none
- **Inputs/outputs:** Preserved diagram parts.
- **Edge cases:** If no stored drawing is present, a placeholder is shown.
- **OOXML mapping:** `a:graphicData` with `dgm:relIds` (`@r:dm`, `@r:lo`, `@r:qs`, `@r:cs`) → data, layout, quick-style, colors and drawing parts, preserved unchanged.
- **Tier:** OUT (the layout definitions are a large proprietary library that would have to be designed from scratch; it is outside the lightweight scope)
- **Depends on:** PAG-IO-001

### PAG-IMG-018 — Drawing canvas and ink
- **User task:** Group several drawings in an area, or draw by hand.
- **Behavior:** The drawing canvas is a container for shapes and is supported for display and simple editing in V2. Ink drawing with a pen or mouse (Draw tab) is not supported; received ink is shown from its stored image and preserved.
- **UI location:** Insert › Shapes › New Drawing Canvas.
- **Inputs/outputs:** Canvas object.
- **Edge cases:** none
- **OOXML mapping:** `wpc:wpc` inside `a:graphicData`.
- **Tier:** V2
- **Depends on:** PAG-IMG-012

### PAG-IMG-019 — Charts in Page documents
- **User task:** Add a chart to a report.
- **Behavior:** Insert › Chart creates a chart using the Grid chart engine (`kb/10_grid/16_charts.md`). The data is stored in an embedded workbook and edited in a small Grid window [UNVERIFIED reference mechanism]. Chart formatting matches Grid. Charts can be inline or floating like pictures.
- **UI location:** Insert › Illustrations › Chart.
- **Inputs/outputs:** Chart part plus embedded workbook.
- **Edge cases:** Linked charts that point to external workbooks keep their cached values.
- **OOXML mapping:** `a:graphicData` with `c:chart/@r:id` → `word/charts/chartN.xml`, with embedded `word/embeddings/*.xlsx` [UNVERIFIED paths].
- **Tier:** V1
- **Depends on:** GRD-CHT-001, PAG-IMG-003

## Sources
- https://support.microsoft.com/en-us/office/insert-pictures-3c51edf4-22e1-460a-b372-9329a8724344
- https://support.microsoft.com/en-us/word/wrap-text-and-move-pictures-in-word
- https://support.microsoft.com/en-us/office/fine-tune-how-text-wraps-around-a-picture-22f1940e-3abb-43fd-a4fb-0900a39b7cf5
- https://support.microsoft.com/en-us/word/move-wordart-a-text-box-or-shape-in-word
- https://support.microsoft.com/en-us/office/crop-a-picture-in-office-14d69647-bc93-4f06-9528-df95103aa1e6
- https://support.microsoft.com/en-us/office/crop-a-picture-to-fit-in-a-shape-1ce8cf89-6a19-4ee4-82ca-4f8e81469590
- https://support.microsoft.com/en-us/office/graphics-visuals/reduce-the-file-size-of-a-picture-in-microsoft-office
- https://support.microsoft.com/en-us/office/align-pictures-shapes-wordart-and-other-objects-in-word-b8c4cada-67d5-446a-b7eb-ea22a44d3153
- https://support.microsoft.com/en-gb/office/use-the-selection-pane-to-manage-objects-in-documents-a6b2fd3e-d769-46c1-9b9c-b94e04a72550
- https://support.microsoft.com/en-us/office/add-shapes-0e492bb4-3f91-43b5-803f-dd0998e0eb89
- https://support.microsoft.com/en-us/office/group-shapes-pictures-or-other-objects-in-word-6d92a2df-836b-42bf-9c38-892007b85492
- https://support.microsoft.com/en-us/office/graphics-visuals/learn-more-about-smartart-graphics
- https://support.microsoft.com/en-us/word/insert-wordart
- https://support.microsoft.com/en-us/word/add-a-drawing-to-a-document
- https://support.microsoft.com/en-us/word/align-text-or-adjust-the-margins-within-a-text-box
- https://support.microsoft.com/en-us/office/edit-svg-images-in-microsoft-365-69f29d39-194a-4072-8c35-dbe5e7ea528c
- https://support.microsoft.com/en-us/office/add-alternative-text-to-a-shape-picture-chart-smartart-graphic-or-other-object-44989b2a-903c-4d9a-b742-6a75b451c669
- https://support.microsoft.com/en-us/accessibility/word/keyboard-shortcuts-in-word
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.wordprocessing.drawing
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.wordprocessing.inline
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.wordprocessing.anchor
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.wordprocessing.wrapsquare
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.wordprocessing.wraptight
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.wordprocessing.wrapthrough
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.wordprocessing.wraptopbottom
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.wordprocessing.wrapnone
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.wordprocessing.horizontalposition
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.wordprocessing.verticalposition
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.wordprocessing.horizontalrelativepositionvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.wordprocessing.verticalrelativepositionvalues
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.wordprocessing.extent
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.wordprocessing.docproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.pictures.picture
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.blip
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.sourcerectangle
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2010.word.drawingshape.wordprocessingshape
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2010.word.drawinggroup.wordprocessinggroup
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2010.word.drawingcanvas.wordprocessingcanvas
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.diagrams.relationshipids
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2010.word.drawingshape.textboxinfo2
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2010.word.drawingshape.textbodyproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.presettextwarp
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.office2010.word.drawingshape.linkedtextbox
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.transform2d
