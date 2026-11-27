---
id: GRD-CHT
title: Grid charts and sparklines
app: grid
tiers_present: [MVP, V1, V2, OUT]
related_files: [kb/10_grid/15_data-tools.md, kb/10_grid/18_file-io.md, kb/30_deck/304_tables-charts.md, kb/20_page/205_images-shapes.md, kb/40_cross-cutting.md]
sources_count: 12
---

# Grid charts and sparklines

Charts are floating objects on a sheet's drawing layer, or they fill a chart sheet (GRD-SHT-008). Page and Deck reuse the same chart model (PAG-IMG and DCK-TBC entries). Chart artwork must be drawn by the product: no reference images or icons may be copied.

**Planner note:** the chart engine is shared by the three editors. It needs a layout engine (axes, ticks, labels, legend placement), a 2-D renderer, and export to vector drawing for PDF (XCT-PDF-001). OOXML stores classic charts in DrawingML Chart (`c:` namespace) and newer chart types in a separate "chartex" (`cx:`) schema. Both must at least round-trip, even where they are not rendered.

### GRD-CHT-001 — Insert a chart
- **User task:** Visualize a block of data.
- **Behavior:**
  - With a data range selected, choosing a chart type creates a chart object over the sheet.
  - Series and categories are inferred: by default the larger dimension becomes categories; headers become series names and category labels.
  - The chart is selected after insertion, and the contextual Chart Design and Format tabs appear.
  - Alt+F1 inserts the default chart type on the sheet; F11 inserts it on a new chart sheet.
- **UI location:** Insert › Charts group (type galleries, All Charts dialog); Alt+F1; F11.
- **Inputs/outputs:** Data range → chart object.
- **Edge cases:** An empty selection inserts an empty chart frame. Non-contiguous selections are allowed (Ctrl+select). "Recommended Charts" is not specified; the product offers the plain gallery.
- **OOXML mapping:** `xl/drawings/drawingN.xml` › `xdr:twoCellAnchor/xdr:graphicFrame` → `c:chart/@r:id` → `xl/charts/chartN.xml` (`c:chartSpace`).
- **Tier:** MVP
- **Depends on:** GRD-CHT-002, GRD-CHT-023

### GRD-CHT-002 — Chart data binding
- **User task:** Keep charts in sync with the data.
- **Behavior:** Each series has a name (a cell or literal), category values (a reference or literal) and values (a reference). Charts redraw when referenced cells change. References adjust with structural edits (GRD-FX-011). A series can reference a table column and then grows with the table. Each series has a plot order. Series may be on the primary or secondary axis.
- **UI location:** Formula bar shows the series formula `=SERIES(name,categories,values,order)` when a series is selected.
- **Inputs/outputs:** Series definitions plus cached values.
- **Edge cases:** References to closed external workbooks use the cached values. Deleting the source gives `#REF!` in the series formula.
- **OOXML mapping:** `c:ser` › `c:idx`, `c:order`, `c:tx/c:strRef`, `c:cat/c:numRef|c:strRef`, `c:val/c:numRef` with `c:f` (formula) and `c:numCache`/`c:strCache` (cached points).
- **Tier:** MVP
- **Depends on:** GRD-FX-034

### GRD-CHT-003 — Select Data Source dialog
- **User task:** Change which cells a chart uses.
- **Behavior:** The dialog shows the chart data range, a series list (Add, Edit, Remove, Move Up/Down), a category axis labels list (Edit), Switch Row/Column, and "Hidden and Empty Cells" (GRD-CHT-004).
- **UI location:** Chart Design › Data › Select Data; chart context menu.
- **Inputs/outputs:** Series edits.
- **Edge cases:** Switch Row/Column is unavailable for pivot charts.
- **OOXML mapping:** As GRD-CHT-002.
- **Tier:** V1
- **Depends on:** GRD-CHT-002

### GRD-CHT-004 — Hidden data, empty cells and #N/A
- **User task:** Control how gaps in data are drawn.
- **Behavior:** By default, hidden rows and columns are not plotted and empty cells are gaps. Options: show empty cells as Gaps, Zero, or Connect data points with line; "Show data in hidden rows and columns"; "Show #N/A as an empty cell".
- **UI location:** Select Data › Hidden and Empty Cells.
- **Inputs/outputs:** Chart flags.
- **Edge cases:** Filtering a source range hides points, which matters for dashboards.
- **OOXML mapping:** `c:chart/c:dispBlanksAs/@val` (gap | zero | span), `c:plotVisOnly`, `c:dispNaAsBlank` (extension) [UNVERIFIED element name].
- **Tier:** V1
- **Depends on:** GRD-CHT-002

### GRD-CHT-005 — Column and bar charts
- **User task:** Compare values across categories.
- **Behavior:** Clustered, Stacked and 100% Stacked, vertical (column) or horizontal (bar). Options: gap width and series overlap. 3-D variants are V2.
- **UI location:** Insert › Charts › Column or Bar.
- **Inputs/outputs:** Chart type.
- **Edge cases:** Negative values extend below the axis. "Invert if negative" fill option.
- **OOXML mapping:** `c:barChart` (`c:barDir` col|bar, `c:grouping` clustered|stacked|percentStacked, `c:gapWidth`, `c:overlap`); `c:bar3DChart` for 3-D.
- **Tier:** MVP
- **Depends on:** GRD-CHT-001

### GRD-CHT-006 — Line charts
- **User task:** Show trends over time.
- **Behavior:** Line, Stacked Line and 100% Stacked Line, with or without markers. Options: smoothed line, marker style and size, drop lines, high-low lines, up/down bars. 3-D Line is V2.
- **UI location:** Insert › Charts › Line.
- **Inputs/outputs:** Chart type.
- **Edge cases:** A category axis with dates becomes a date axis with time scaling (GRD-CHT-019).
- **OOXML mapping:** `c:lineChart` (`c:grouping`, `c:marker`, `c:smooth`); `c:line3DChart`.
- **Tier:** MVP
- **Depends on:** GRD-CHT-001

### GRD-CHT-007 — Pie and doughnut charts
- **User task:** Show parts of a whole.
- **Behavior:** Pie (single series) and Doughnut (one or more rings). Options: angle of first slice, point explosion, and doughnut hole size. Pie of Pie and Bar of Pie (split series into a secondary plot) are V2. 3-D Pie is V2.
- **UI location:** Insert › Charts › Pie or Doughnut.
- **Inputs/outputs:** Chart type.
- **Edge cases:** Negative values are drawn as their absolute value [UNVERIFIED]. With several series, a pie shows only the first.
- **OOXML mapping:** `c:pieChart`, `c:doughnutChart` (`c:holeSize`, `c:firstSliceAng`), `c:ofPieChart`, `c:pie3DChart`.
- **Tier:** MVP
- **Depends on:** GRD-CHT-001

### GRD-CHT-008 — Area charts
- **User task:** Show magnitude over time.
- **Behavior:** Area, Stacked Area and 100% Stacked Area (2-D in V1, 3-D in V2).
- **UI location:** Insert › Charts › Line or Area.
- **Inputs/outputs:** Chart type.
- **Edge cases:** Non-stacked areas can hide each other; the reference recommends line charts in that case.
- **OOXML mapping:** `c:areaChart`, `c:area3DChart`.
- **Tier:** V1
- **Depends on:** GRD-CHT-001

### GRD-CHT-009 — XY scatter and bubble charts
- **User task:** Plot numeric pairs, for example measurements.
- **Behavior:** Scatter with markers only, with smooth or straight lines (with or without markers). Both axes are value axes. Bubble charts add a third value for bubble size (2-D in V1; 3-D effect in V2).
- **UI location:** Insert › Charts › X Y (Scatter) or Bubble.
- **Inputs/outputs:** Chart type; series with x and y (and size) references.
- **Edge cases:** Non-numeric x values make the x values 1, 2, 3, … [UNVERIFIED].
- **OOXML mapping:** `c:scatterChart` (`c:scatterStyle`, `c:xVal`, `c:yVal`), `c:bubbleChart` (`c:bubbleSize`, `c:bubbleScale`).
- **Tier:** V1
- **Depends on:** GRD-CHT-001

### GRD-CHT-010 — Stock charts
- **User task:** Show high/low/close (and open, volume) prices.
- **Behavior:** Four variants: High-Low-Close; Open-High-Low-Close; Volume-High-Low-Close; Volume-Open-High-Low-Close. Series must be in that order.
- **UI location:** Insert › Charts › Waterfall, Funnel, Stock, Surface or Radar › Stock.
- **Inputs/outputs:** Chart type.
- **Edge cases:** A wrong series order gives an error message on creation.
- **OOXML mapping:** `c:stockChart` (with `c:hiLowLines`, `c:upDownBars`), combined with `c:barChart` for volume.
- **Tier:** V2
- **Depends on:** GRD-CHT-006

### GRD-CHT-011 — Surface charts
- **User task:** Show values over two dimensions.
- **Behavior:** 3-D Surface, Wireframe 3-D Surface, Contour, and Wireframe Contour. Colors are banded by value range.
- **UI location:** Insert › Charts › Surface.
- **Inputs/outputs:** Chart type.
- **Edge cases:** Needs a 3-D view model (rotation, perspective).
- **OOXML mapping:** `c:surfaceChart`, `c:surface3DChart`; `c:view3D`.
- **Tier:** V2
- **Depends on:** GRD-CHT-001

### GRD-CHT-012 — Radar charts
- **User task:** Compare several variables on radial axes.
- **Behavior:** Radar, Radar with Markers, and Filled Radar.
- **UI location:** Insert › Charts › Radar.
- **Inputs/outputs:** Chart type.
- **Edge cases:** none
- **OOXML mapping:** `c:radarChart` (`c:radarStyle`).
- **Tier:** V2
- **Depends on:** GRD-CHT-001

### GRD-CHT-013 — Combo charts and secondary axis
- **User task:** Mix chart types or scales, for example revenue as columns and margin as a line.
- **Behavior:** Each series picks its own 2-D type (column, line, area, scatter, bubble) and can be put on the secondary axis. Presets: Clustered Column–Line, Clustered Column–Line on Secondary Axis, Stacked Area–Clustered Column, and Custom.
- **UI location:** Insert › Charts › Combo; Change Chart Type › Combo.
- **Inputs/outputs:** Per-series type and axis.
- **Edge cases:** Only 2-D types can be combined.
- **OOXML mapping:** Several chart-type elements inside one `c:plotArea`, sharing or using separate `c:axId` pairs.
- **Tier:** V1
- **Depends on:** GRD-CHT-005, GRD-CHT-006

### GRD-CHT-014 — Treemap and sunburst charts
- **User task:** Show hierarchical proportions.
- **Behavior:** A treemap shows nested rectangles by category levels, with label options (overlapping, banner). A sunburst shows rings by hierarchy level. Neither has subtypes.
- **UI location:** Insert › Charts › Hierarchy.
- **Inputs/outputs:** Hierarchy columns plus values.
- **Edge cases:** Requires the chartex schema.
- **OOXML mapping:** `xl/charts/chartExN.xml` (`cx:chartSpace`, `cx:series/@layoutId` = treemap|sunburst) [UNVERIFIED part name].
- **Tier:** V2
- **Depends on:** GRD-CHT-001

### GRD-CHT-015 — Statistical charts: histogram, Pareto, box and whisker
- **User task:** Show distributions.
- **Behavior:**
  - Histogram: bins by category, automatic, bin width or number of bins, with overflow and underflow bins.
  - Pareto: sorted histogram plus a cumulative % line.
  - Box & Whisker: quartiles, median, mean marker and outliers; the quartile method can be inclusive or exclusive.
- **UI location:** Insert › Charts › Statistic.
- **Inputs/outputs:** Data.
- **Edge cases:** Requires the chartex schema.
- **OOXML mapping:** chartex `cx:series/@layoutId` = clusteredColumn (histogram with `cx:binning`) | paretoLine | boxWhisker [UNVERIFIED].
- **Tier:** V2
- **Depends on:** GRD-CHT-001

### GRD-CHT-016 — Waterfall and funnel charts
- **User task:** Show running totals, or stage-by-stage drop-off.
- **Behavior:** A waterfall shows increases and decreases as floating columns, with points that can be set as totals. A funnel shows values by stage as centered bars.
- **UI location:** Insert › Charts › Waterfall/Funnel.
- **Inputs/outputs:** Data.
- **Edge cases:** Requires the chartex schema.
- **OOXML mapping:** chartex `@layoutId` = waterfall | funnel [UNVERIFIED].
- **Tier:** V2
- **Depends on:** GRD-CHT-001

### GRD-CHT-017 — Map charts
- **User task:** Color geographic regions by value.
- **Behavior:** Not supported. The reference resolves region names to geography using an online service [UNVERIFIED mechanism]. Map charts in received files are preserved, and their stored fallback image is displayed when present [UNVERIFIED that a fallback exists].
- **UI location:** none
- **Inputs/outputs:** none
- **Edge cases:** none
- **OOXML mapping:** chartex `@layoutId="regionMap"` [UNVERIFIED] preserved.
- **Tier:** OUT (needs online geocoding and boundary data; violates the offline constraint)
- **Depends on:** GRD-CHT-001

### GRD-CHT-018 — Chart elements and quick layouts
- **User task:** Add titles, legend, labels and gridlines.
- **Behavior:**
  - The Chart Elements button (the "+" beside the chart) and Add Chart Element toggle and position: Chart Title, Axes, Axis Titles, Data Labels (positions; value, series name, category name, percentage for pies), Data Table, Error Bars (GRD-CHT-021), Gridlines (major and minor, per axis), Legend (positions), Lines, Trendline (GRD-CHT-020) and Up/Down Bars.
  - Quick Layout applies preset combinations.
  - Titles can be linked to a cell (=Sheet1!A1).
- **UI location:** Chart Elements button; Chart Design › Chart Layouts.
- **Inputs/outputs:** Element settings.
- **Edge cases:** Elements not supported by a type (for example axes on a pie) are hidden.
- **OOXML mapping:** `c:title`, `c:autoTitleDeleted`, `c:legend` (`c:legendPos`), `c:dLbls`, `c:dTable`, `c:majorGridlines`/`c:minorGridlines` inside axes.
- **Tier:** MVP
- **Depends on:** GRD-CHT-001

### GRD-CHT-019 — Axis options
- **User task:** Control scale and look of axes.
- **Behavior:** Value axis: min, max, major and minor units, logarithmic scale (base), display units (thousands, millions), reverse order, crossing point, and number format (linked to the source or custom). Category axis: text axis or date axis (base unit days, months or years), label interval, and label position. Tick marks and label orientation can be set.
- **UI location:** Format Axis pane.
- **Inputs/outputs:** Axis settings.
- **Edge cases:** Logarithmic scales with values ≤ 0 show a warning and skip the points [UNVERIFIED].
- **OOXML mapping:** `c:valAx`, `c:catAx`, `c:dateAx`, `c:serAx` (`c:scaling` with `c:min`/`c:max`/`c:logBase`/`c:orientation`, `c:majorUnit`, `c:numFmt`, `c:crosses`, `c:dispUnits`).
- **Tier:** V1
- **Depends on:** GRD-CHT-018

### GRD-CHT-020 — Trendlines
- **User task:** Show the trend of a series.
- **Behavior:** Types: Linear, Exponential, Logarithmic, Polynomial (order 2–6), Power, and Moving Average (period n; it plots n−1 fewer points than the series). Options: forecast forward and backward, set intercept, display equation, and display R² [UNVERIFIED: the polynomial order range and these display options were not confirmed in the fetched page].
- **UI location:** Chart Elements › Trendline; Format Trendline pane.
- **Inputs/outputs:** Trendline definition.
- **Edge cases:** Exponential and power types require positive values. Results must match LINEST/LOGEST computations (`statistical-2.md`) [UNVERIFIED parity].
- **OOXML mapping:** `c:ser/c:trendline` (`c:trendlineType`, `c:order`, `c:period`, `c:forward`, `c:backward`, `c:intercept`, `c:dispRSqr`, `c:dispEq`).
- **Tier:** V1
- **Depends on:** GRD-CHT-018

### GRD-CHT-021 — Error bars
- **User task:** Show measurement uncertainty.
- **Behavior:** Standard Error, Percentage, Standard Deviation, Fixed value, or Custom (+ and − references), for the vertical and (for XY) horizontal direction, with end-cap style.
- **UI location:** Chart Elements › Error Bars; Format Error Bars pane.
- **Inputs/outputs:** Error bar definition.
- **Edge cases:** Standard-error and standard-deviation amounts follow documented formulas over all series points.
- **OOXML mapping:** `c:errBars` (`c:errDir`, `c:errBarType`, `c:errValType`, `c:val`, `c:plus`, `c:minus`).
- **Tier:** V2
- **Depends on:** GRD-CHT-018

### GRD-CHT-022 — Chart styles, colors and element formatting
- **User task:** Make charts look consistent and on-brand.
- **Behavior:** The Chart Styles gallery and Change Colors (theme-based palettes) apply quickly. The Format pane formats the selected element: fill (solid, gradient, picture, pattern), border or line (color, width, dash), effects (shadow and glow are V2), and text formatting for labels and titles. Reset to Match Style undoes custom formatting.
- **UI location:** Chart Design › Chart Styles; Format tab; Format pane (Ctrl+1 on a chart element).
- **Inputs/outputs:** Shape properties.
- **Edge cases:** The reference's style definitions are stored as style and color parts. The product must keep them, but may render with its own style set [Planner decision; see OQ list].
- **OOXML mapping:** `c:spPr`, `c:txPr` (DrawingML); `c:style`; `xl/charts/styleN.xml` and `colorsN.xml` (chart style and color parts) [UNVERIFIED names].
- **Tier:** V1
- **Depends on:** GRD-CHT-001, GRD-FMT-017

### GRD-CHT-023 — Move, resize and copy charts
- **User task:** Place a chart where it is needed.
- **Behavior:** Drag the chart to move it, and its handles to resize it (Shift keeps proportions). "Move Chart" places it on a chart sheet or another sheet. Copy and paste duplicates it, keeping the source references. Positioning: move and size with cells, move but don't size, or don't move or size.
- **UI location:** Chart frame; Chart Design › Location › Move Chart; Format Chart Area › Properties.
- **Inputs/outputs:** Anchor.
- **Edge cases:** Copying a chart to another workbook keeps references to the source workbook (external links, GRD-FX-017) [UNVERIFIED as reference default].
- **OOXML mapping:** `xdr:twoCellAnchor` (`@editAs` = twoCell|oneCell|absolute), `xdr:from`/`xdr:to`.
- **Tier:** MVP
- **Depends on:** GRD-SHT-001

### GRD-CHT-024 — Chart round-trip fidelity
- **User task:** Open and save files with charts without breaking them.
- **Behavior:** Every chart part is preserved on save, including types, elements and formatting the product does not render. Charts of unsupported types (V2 or OUT) are shown using the cached data with a "not supported" placeholder, or a stored fallback image when available, and are written back unchanged unless their data range changes.
- **UI location:** none
- **Inputs/outputs:** Chart parts.
- **Edge cases:** Editing the source data of an unsupported chart keeps its cache stale until a supporting application recalculates it. A notice is shown [product decision; see OQ list].
- **OOXML mapping:** All `xl/charts/*`, `xl/drawings/*` parts and relationships; `mc:AlternateContent` fallbacks.
- **Tier:** MVP
- **Depends on:** GRD-IO-001

### GRD-CHT-025 — Chart templates
- **User task:** Reuse a customized chart design.
- **Behavior:** Save as Template writes a `.crtx` file to the data folder's `templates/`. Change Chart Type › Templates applies it.
- **UI location:** Chart context menu › Save as Template; Insert Chart › All Charts › Templates.
- **Inputs/outputs:** `.crtx` file.
- **Edge cases:** none
- **OOXML mapping:** `.crtx` package [UNVERIFIED structure].
- **Tier:** V2
- **Depends on:** GRD-CHT-022, SHL-PRT-001

### GRD-CHT-026 — Sparklines
- **User task:** Show a tiny trend chart inside a cell next to the data.
- **Behavior:** Insert › Sparklines creates Line, Column or Win/Loss sparklines for a data range into a location range (one sparkline per row or column), as a group. The Sparkline tab offers: Show (Markers for line, confirmed; High Point, Low Point, Negative Points, First Point and Last Point [UNVERIFIED]), Style, Sparkline Color and Marker Color, Group/Ungroup, Clear, and Edit Data (including hidden and empty cells handling).
- **UI location:** Insert › Sparklines; Sparkline tab.
- **Inputs/outputs:** Sparkline group.
- **Edge cases:** Sparklines are drawn in the cell background, and the cell can still hold text. Deleting the data source leaves empty sparklines.
- **OOXML mapping:** `sheetN.xml` › `extLst/ext` › `x14:sparklineGroups/x14:sparklineGroup` (`@type`, `@markers`, `@high`, `@low`, `@negative`, `@displayEmptyCellsAs`, colors) › `x14:sparklines/x14:sparkline` (`xm:f`, `xm:sqref`).
- **Tier:** V1
- **Depends on:** GRD-CHT-002

### GRD-CHT-027 — Sparkline axis options
- **User task:** Compare sparklines on a common scale.
- **Behavior:** Horizontal axis: general, or date axis; Show Axis (a zero line); Plot Data Right-to-Left. Vertical minimum and maximum: Automatic for each sparkline, Same for all sparklines, or Custom value.
- **UI location:** Sparkline › Group › Axis.
- **Inputs/outputs:** Axis settings.
- **Edge cases:** A date axis spaces points by date gaps.
- **OOXML mapping:** `x14:sparklineGroup` (`@displayXAxis`, `@dateAxis`, `@minAxisType`, `@maxAxisType`, `@manualMin`, `@manualMax`, `@rightToLeft`).
- **Tier:** V2
- **Depends on:** GRD-CHT-026

## Sources
- https://support.microsoft.com/en-us/excel/available-chart-types-in-office
- https://support.microsoft.com/en-us/excel/get-started/create-a-chart-from-start-to-finish
- https://support.microsoft.com/en-us/office/select-data-for-a-chart-5fca57b7-8c52-4e09-979a-631085113862
- https://support.microsoft.com/en-us/office/display-empty-cells-null-n-a-values-and-hidden-worksheet-data-in-a-chart-a1ee6f0c-192f-4248-abeb-9ca49cb92274
- https://support.microsoft.com/en-us/office/excelexp/add-a-trend-or-moving-average-line-to-a-chart
- https://support.microsoft.com/en-us/office/add-change-or-remove-error-bars-in-a-chart
- https://support.microsoft.com/en-us/office/add-or-remove-data-labels-in-a-chart-884bf2f1-2e29-454e-8b42-f467c9f4eb2d
- https://support.microsoft.com/en-us/office/create-a-combination-chart-cf2c969a-b11e-4a62-bb8f-da021177452f
- https://support.microsoft.com/en-us/powerpoint/change-the-layout-or-style-of-a-chart
- https://support.microsoft.com/en-us/excel/get-started/use-sparklines-to-show-data-trends
- https://support.microsoft.com/en-us/office/sparkline-axes-6f921c03-525c-4d91-be70-9ccf0a36dd14
- https://support.microsoft.com/en-us/accessibility/excel/keyboard-shortcuts-in-excel
