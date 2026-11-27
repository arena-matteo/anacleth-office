---
id: DCK-TBC
title: Deck tables and charts
app: deck
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/20_page/204_tables.md, kb/10_grid/16_charts.md, kb/30_deck/303_text-shapes-images.md, kb/30_deck/305_transitions-animations.md, kb/30_deck/308_file-io.md]
sources_count: 25
---

# Deck tables and charts

Deck tables are DrawingML tables inside a graphic frame. Their editing behavior matches Page tables (`kb/20_page/204_tables.md`), but the storage is different, they cannot break across slides, and their styles come from a presentation-wide table style list. Deck charts use the Grid chart engine (`kb/10_grid/16_charts.md`) with an embedded workbook for the data.

### DCK-TBC-001 — Insert a table
- **User task:** Show data in rows and columns on a slide.
- **Behavior:** Insert › Table offers a grid picker or the Insert Table dialog (number of columns and rows). The table icon in a content placeholder does the same. Draw Table draws a table freehand [UNVERIFIED for Deck]. Tables can be pasted from Page or Grid as native tables (XCT-CLP-003). The new table takes the default table style of the theme.
- **UI location:** Insert › Tables › Table; content placeholder icon.
- **Inputs/outputs:** Table in a graphic frame.
- **Edge cases:** Tables do not flow to the next slide. Overflowing rows extend past the slide edge, and a warning is shown [product decision]. Pasting tables from Page or Grid ships with XCT-CLP-003 (V1).
- **OOXML mapping:** `p:graphicFrame` › `a:graphic/a:graphicData` › `a:tbl` (`a:tblPr`, `a:tblGrid/a:gridCol/@w`, `a:tr/@h` › `a:tc` › `a:txBody`, `a:tcPr`).
- **Tier:** MVP
- **Depends on:** DCK-OBJ-001

### DCK-TBC-002 — Edit table structure
- **User task:** Add or remove rows and columns, merge cells.
- **Behavior:**
  - Table Layout offers Insert Above, Below, Left and Right; Delete Rows, Columns or Table; Merge Cells (adjacent cells only); and Split Cells (into a given number of rows and columns).
  - The mini toolbar's Insert and Delete do the same.
  - Tab moves to the next cell, and Tab in the last cell adds a row.
  - Cell size: set row height and column width, Distribute Rows and Distribute Columns. Cell margins and vertical alignment can be set, and text direction can be changed per cell.
- **UI location:** Table Layout tab; mini toolbar; context menu.
- **Inputs/outputs:** Table structure.
- **Edge cases:** Non-adjacent cells cannot be merged. Merged cells keep all their text.
- **OOXML mapping:** `a:tc` (`@gridSpan`, `@rowSpan`, `@hMerge`, `@vMerge`); `a:tcPr` (`@marL`, `@marR`, `@marT`, `@marB`, `@anchor`, `@vert`).
- **Tier:** MVP
- **Depends on:** DCK-TBC-001

### DCK-TBC-003 — Table styles and formatting
- **User task:** Make tables readable and on-brand.
- **Behavior:**
  - The Table Design tab shows a Table Styles gallery. The styles are derived from theme colors, and the gallery content is the product's own.
  - Clear Table removes the style.
  - Table Style Options: Header Row, Total Row, Banded Rows, First Column, Last Column, Banded Columns.
  - Formatting tools: Shading (including the table background), Borders, and Effects (cell bevel, shadow, reflection).
  - Draw Borders sets pen style, weight and color. Its Eraser, or Shift while drawing, removes borders between cells.
- **UI location:** Table Design tab.
- **Inputs/outputs:** Table style reference and flags; cell formatting.
- **Edge cases:** Received table styles are used as stored, and their definitions are preserved.
- **OOXML mapping:** `a:tblPr` (`@firstRow`, `@lastRow`, `@bandRow`, `@firstCol`, `@lastCol`, `@bandCol`) › `a:tableStyleId`; `ppt/tableStyles.xml` [UNVERIFIED part name] `a:tblStyleLst` (`@def`).
- **Tier:** V1
- **Depends on:** DCK-TBC-001, DCK-MST-005

### DCK-TBC-004 — Animate parts of a table
- **User task:** Reveal table rows one at a time.
- **Behavior:** Tables animate as a single object (DCK-ANI). The reference's workaround converts a table to a group of drawing objects, losing table behavior and some effects, or uses separate tables. Deck offers the same conversion as an explicit command ("Convert to Shapes") with a warning [product decision].
- **UI location:** Context menu on a table [product decision].
- **Inputs/outputs:** Group of shapes.
- **Edge cases:** The conversion removes cell bevel, shadow, reflection and gradient, picture and texture fills.
- **OOXML mapping:** Table replaced by `p:grpSp` of shapes.
- **Tier:** V2
- **Depends on:** DCK-TBC-001, DCK-ANI-001

### DCK-TBC-005 — Insert a chart
- **User task:** Visualize data on a slide.
- **Behavior:** Insert › Chart, or the chart icon in a content placeholder, opens the chart type gallery (GRD-CHT types). A small data window holds sample data that the user replaces. The chart and its formatting behave as in Grid (GRD-CHT-018…022).
- **UI location:** Insert › Illustrations › Chart; Chart Design and Format tabs.
- **Inputs/outputs:** Chart part plus embedded workbook.
- **Edge cases:** Chart types not yet supported are shown from their cached rendering and preserved (GRD-CHT-024).
- **OOXML mapping:** `p:graphicFrame` › `a:graphicData` › `c:chart/@r:id` → `ppt/charts/chartN.xml` with an embedded workbook part [UNVERIFIED paths].
- **Tier:** MVP
- **Depends on:** GRD-CHT-001, GRD-CHT-024

### DCK-TBC-006 — Edit chart data
- **User task:** Change the numbers behind a chart.
- **Behavior:** Chart Design › Edit Data opens the embedded data in a Grid window. "Edit Data in Grid" opens it as a full Grid workbook [product naming of the reference's "Edit Data in Excel"]. Changes update the chart. Charts linked to an external workbook use Refresh Data to update them from the file.
- **UI location:** Chart Design › Data › Edit Data; Refresh Data.
- **Inputs/outputs:** Embedded or linked workbook.
- **Edge cases:** A missing linked source keeps the cached values and shows a warning. Refresh never contacts the network.
- **OOXML mapping:** Chart part's relationship to the embedded package or an external link; `c:externalData` [UNVERIFIED].
- **Tier:** MVP
- **Depends on:** DCK-TBC-005, GRD-IO-001

### DCK-TBC-007 — Paste Grid tables and charts (link, embed, picture)
- **User task:** Reuse data from a Grid workbook.
- **Behavior:** Pasting cells or a chart from Grid offers:
  - Keep Source Formatting: an editable Deck table or chart.
  - Use Destination Theme.
  - Embed: a copy that edits in Grid.
  - Link Data: the chart or table stays linked to the saved workbook; Update Link or Refresh Data updates it.
  - Picture: a static image.
  - Keep Text Only.

  Linked objects show the data from the linked workbook range or sheet.
- **UI location:** Home › Paste options; Paste Special.
- **Inputs/outputs:** Table, chart, embedded workbook, link or picture.
- **Edge cases:** Links are stored as file paths, which break when files move. The portable layout makes relative paths preferable [product decision; see the open questions].
- **OOXML mapping:** Native `a:tbl` or chart; or `p:graphicFrame` › `p:oleObj` (`@progId`, `@r:id`, linked or embedded); or `p:pic`.
- **Tier:** V1
- **Depends on:** DCK-TBC-005, XCT-CLP-003

### DCK-TBC-008 — Animate charts by series or category
- **User task:** Build up a chart step by step during the talk.
- **Behavior:** After an entrance effect (for example Wipe for column charts or Wheel for pie charts) is applied to a chart, Effect Options › Sequence offers: As One Object, By Series, By Category, By Element in Series, By Element in Category (the reference describes whole series, whole categories, or each element; only "By Series" is confirmed by name [UNVERIFIED other labels]). The chart background and gridlines can be left out of the animation.
- **UI location:** Animations › Effect Options; Animation pane.
- **Inputs/outputs:** Animation build settings.
- **Edge cases:** Chart types without series structure animate only as one object.
- **OOXML mapping:** `p:timing` with `p:bldGraphic` and `p:bldSub/a:bldChart` (`@bld` series | category | seriesEl | categoryEl, `@animBg`) [UNVERIFIED names].
- **Tier:** V2
- **Depends on:** DCK-TBC-005, DCK-ANI-001

### DCK-TBC-009 — Embedded Grid worksheet object
- **User task:** Place a live worksheet on a slide.
- **Behavior:** Insert › Table › Excel Spreadsheet creates an embedded worksheet object that is edited in place by double-clicking it. Deck instead offers "Grid Worksheet", which embeds a Grid workbook as an object edited in a Grid window [product decision]. Other OLE objects in received files are shown as their stored pictures and preserved (OUT for editing).
- **UI location:** Insert › Tables › Table › Grid Worksheet.
- **Inputs/outputs:** Embedded package object.
- **Edge cases:** Received OLE objects from other programs cannot be activated.
- **OOXML mapping:** `p:graphicFrame` › `p:oleObj` (`@progId`, `@r:id`) with a fallback picture.
- **Tier:** V2
- **Depends on:** DCK-TBC-007, GRD-IO-002

### DCK-TBC-010 — SmartArt on slides
- **User task:** Turn bullet text into a diagram.
- **Behavior:** Not supported for creation or editing; see PAG-IMG-017. Received SmartArt is shown from its stored drawing and preserved. "Convert to SmartArt" from text is not offered.
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** none
- **OOXML mapping:** `dgm:relIds` parts preserved.
- **Tier:** OUT (same reason as PAG-IMG-017: a large proprietary layout library that would have to be designed from scratch, outside the lightweight scope)
- **Depends on:** PAG-IMG-017

## Sources
- https://support.microsoft.com/en-us/powerpoint/training/add-a-table-to-a-slide
- https://support.microsoft.com/en-us/powerpoint/merge-or-split-table-cells-in-powerpoint
- https://support.microsoft.com/en-us/powerpoint/add-or-delete-table-rows-and-columns
- https://support.microsoft.com/en-us/powerpoint/change-the-look-of-a-table
- https://support.microsoft.com/en-gb/office/i-want-to-animate-individual-cells-rows-or-columns-in-my-table-a161e49c-3801-4385-95b4-de84253593d1
- https://support.microsoft.com/en-us/office/use-charts-and-graphs-in-your-presentation-c74616f1-a5b2-4a37-8695-fbcc043bf526
- https://support.microsoft.com/en-us/office/change-the-data-in-an-existing-chart-539c9840-7412-4da3-ab06-fcf318e996df
- https://support.microsoft.com/en-us/office/insert-a-linked-excel-chart-in-powerpoint-6c081407-e683-4424-a425-b4ab483d6edd
- https://support.microsoft.com/en-gb/powerpoint/change-the-plotting-order-of-categories-values-or-data-series
- https://support.microsoft.com/en-gb/office/video-animate-charts-and-smartart-0d713521-23c2-46aa-9824-2811297baad7
- https://support.microsoft.com/en-us/office/present-data-in-a-chart-58516b99-55fc-4f45-ac81-cc6868a18a8a
- https://support.microsoft.com/en-us/powerpoint/insert-and-update-excel-data-in-powerpoint
- https://support.microsoft.com/en-us/office/use-keyboard-shortcuts-to-create-powerpoint-presentations-ebb3d20e-dcd4-444f-a38e-bb5c5ed180f4
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.table
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.tableproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.tablegrid
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.gridcolumn
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.tablerow
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.tablecell
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.tablecellproperties
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.tablestyleid
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.tablestylelist
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.drawing.charts.chartreference
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.oleobject
- https://learn.microsoft.com/en-us/dotnet/api/documentformat.openxml.presentation.graphicframe
