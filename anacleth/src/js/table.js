// Anacleth Table: grid view, selection and in-cell editing, backed by the Rust engine
// (GRD-CEL-002/004/006/007, GRD-UI-001/003/005). Values and their formatted text come from
// the core; this module only shows them and sends what the user types.
import { backend } from "./bridge.js";
import { barCss, iconCss } from "./cficons.js";
import { t } from "./i18n.js";
import { logger } from "./log.js";

const $ = (id) => document.getElementById(id);
// The extent that scrolls (grows with the data and the selection, up to the sheet's limits):
// whole rows and columns mean these, so that formatting a column does not touch a million cells.
export let COLS = 26;
export let ROWS = 200;

let log = logger("table");
let grid;
let editor; // <input> floating over the cell being edited
const cells = new Map(); // "r,c" -> {input, display, kind}
const sel = { r: 0, c: 0 }; // active cell (where typing goes)
const ext = { r: 0, c: 0 }; // other corner of the selected range
let dragging = false;
const selectionListeners = [];
const selectionEndListeners = [];
const historyListeners = [];
let marquee = null; // dashed outline around copied cells: {g, el, sheet}
let zoom = 1; // zoom of the sheet shown (GRD-UI-006): the table is scaled with CSS zoom
const zoomListeners = [];
// Sheets (GRD-SHT): the tabs as the core sent them, the active one, and where the selection
// was on each sheet, so that coming back to a sheet finds it again.
let sheets = [];
let activeSheet = null;
const sheetSelection = new Map(); // sheet id -> {r, c, er, ec}
const sheetsListeners = [];
let editing = null; // {r, c, from: "cell" | "bar"}
let setStatus = () => {};
let onEdited = () => {};

// Colors a number format can ask for ([Red], [Blue], …), toned for paper.
const FORMAT_COLORS = {
  black: "#2b241a", blue: "#2f5d9e", cyan: "#2a8a8f", green: "#3f7d33",
  magenta: "#9b3b86", red: "#b33a2a", white: "#9c9384", yellow: "#a88a18",
};

export function colName(n) {
  let s = "";
  for (n += 1; n > 0; n = Math.floor((n - 1) / 26)) s = String.fromCharCode(65 + ((n - 1) % 26)) + s;
  return s;
}
const addr = (r, c) => `${colName(c)}${r + 1}`;

/* ---------- cell formatting (GRD-FMT) ---------- */

import { FONT_NAMES, fontStack } from "./ui.js";
export { FONT_NAMES, fontStack };
const EDGE_CSS = {
  thin: "1px solid", medium: "2px solid", thick: "3px solid", dashed: "1px dashed",
  dotted: "1px dotted", hair: "1px dotted", double: "3px double",
};
const edgeCss = (e) => (e ? `${EDGE_CSS[e.style] ?? "1px solid"} #${e.color ?? "000000"}` : "");
const styleAt = (r, c) => {
  const v = cells.get(`${r},${c}`);
  const k = `${r},${c}`;
  return cfMap.has(k) || tableMap.has(k) ? effective(v ?? blankView(r, c)).style : v?.style;
};

/* ---------- conditional formatting (GRD-FMT-020) ---------- */

// What the rules format, cell by cell, as the core sent it: shown over the cell's own
// formatting, never stored in it.
let cfMap = new Map(); // "r,c" -> {bold, italic, underline, strike, color, fill, border*, display, numColor}
const blankView = (row, col) => ({ row, col, input: "", display: "", kind: "empty", color: null });

/* ---------- tables (GRD-TBL-002): the table style, under the cell's own formatting ---------- */

let tableMap = new Map(); // "r,c" -> {fill, color, bold, borderTop, borderBottom}
const tableEdge = (text) => {
  if (!text) return undefined;
  const [style, color] = text.split(" ");
  return { style, color };
};

/** Takes the new table looks; returns the cells whose look changed. */
function takeTables(list = []) {
  const next = new Map(list.map((c) => [`${c.row},${c.col}`, c]));
  const changed = [];
  for (const [k, v] of tableMap) if (JSON.stringify(next.get(k)) !== JSON.stringify(v)) changed.push(k);
  for (const k of next.keys()) if (!tableMap.has(k)) changed.push(k);
  tableMap = next;
  return changed;
}

/** The view of a cell with its table style and conditional format applied. */
function effective(view) {
  const key = `${view.row},${view.col}`;
  const cf = cfMap.get(key);
  const tc = tableMap.get(key);
  if (!cf && !tc) return view;
  let s = { ...(view.style ?? {}) };
  if (tc) {
    const base = {};
    if (tc.fill) base.fill = tc.fill;
    if (tc.color) base.color = tc.color;
    if (tc.bold) base.bold = true;
    if (tc.borderTop) base.borderTop = tableEdge(tc.borderTop);
    if (tc.borderBottom) base.borderBottom = tableEdge(tc.borderBottom);
    for (const [k, v] of Object.entries(s)) if (v != null && v !== false) base[k] = v;
    s = base;
  }
  if (!cf) return { ...view, style: s };
  for (const k of ["bold", "italic", "strike", "color", "fill", "borderTop", "borderRight", "borderBottom", "borderLeft"]) if (cf[k] != null) s[k] = cf[k];
  if (cf.underline) s.underline = cf.underline === "none" ? undefined : cf.underline;
  const out = { ...view, style: s, cfBar: cf.bar ?? null, cfIcon: cf.icon ?? null };
  if (cf.display != null) {
    out.display = cf.display;
    out.color = cf.numColor ?? null;
  } else if (cf.color) {
    out.color = null; // the rule's font color wins over the number format's
  }
  return out;
}

/** Takes the new conditional formats; returns the cells whose look changed. */
function takeCf(list = []) {
  const next = new Map(list.map((c) => [`${c.row},${c.col}`, c]));
  const changed = [];
  for (const [k, v] of cfMap) if (JSON.stringify(next.get(k)) !== JSON.stringify(v)) changed.push(k);
  for (const k of next.keys()) if (!cfMap.has(k)) changed.push(k);
  cfMap = next;
  return changed;
}

/** Applies a cell's font, fill and alignment (borders: paintBorders). */
function applyStyle(el, view) {
  const s = view.style ?? {};
  const st = el.style;
  st.fontFamily = s.font ? fontStack(s.font) : "";
  st.fontSize = s.size ? `${s.size}pt` : "";
  st.fontWeight = s.bold ? "700" : "";
  st.fontStyle = s.italic ? "italic" : "";
  const deco = [s.underline ? "underline" : "", s.strike ? "line-through" : ""].filter(Boolean).join(" ");
  st.textDecoration = deco;
  st.textDecorationStyle = s.underline === "double" ? "double" : "";
  // A color asked by the number format wins over the font color, as in the reference.
  st.color = view.color ? (FORMAT_COLORS[view.color] ?? "") : s.color ? `#${s.color}` : "";
  if (s.fill) st.setProperty("--fill", `#${s.fill}`);
  else st.removeProperty("--fill");
  st.textAlign = s.hAlign ?? "";
  st.verticalAlign = s.vAlign === "center" ? "middle" : s.vAlign ?? "";
  st.whiteSpace = s.wrap ? "pre-wrap" : "";
  st.paddingLeft = s.indent ? `${6 + s.indent * 9}px` : "";
  // Data bar and icon of the conditional formatting (GRD-FMT-023, 025): images under the text
  const layers = [];
  if (view.cfIcon) {
    layers.push([iconCss(view.cfIcon.set, view.cfIcon.index), "14px 14px", "3px 50%"]);
    st.paddingLeft = `${(s.indent ? 6 + s.indent * 9 : 6) + 16}px`;
  }
  if (view.cfBar) layers.push([barCss(view.cfBar), "100% calc(100% - 4px)", "0 50%"]);
  el.classList.toggle("cf-img", layers.length > 0);
  if (layers.length) {
    st.setProperty("--cf-img", layers.map((l) => l[0]).join(", "));
    st.setProperty("--cf-size", layers.map((l) => l[1]).join(", "));
    st.setProperty("--cf-pos", layers.map((l) => l[2]).join(", "));
  } else {
    st.removeProperty("--cf-img");
    st.removeProperty("--cf-size");
    st.removeProperty("--cf-pos");
  }
}

/** Borders of a cell. A shared edge belongs to both cells (GRD-FMT-005), so each cell
 *  draws its bottom and right edges, taking the neighbour's top/left when it has none;
 *  the first row and column also draw their own top/left. */
function paintBorders(r, c) {
  const el = td(r, c);
  if (!el) return;
  const s = styleAt(r, c) ?? {};
  const below = styleAt(r + 1, c);
  const right = styleAt(r, c + 1);
  el.style.borderBottom = edgeCss(s.borderBottom ?? below?.borderTop);
  el.style.borderRight = edgeCss(s.borderRight ?? right?.borderLeft);
  el.style.borderTop = r === 0 ? edgeCss(s.borderTop) : "";
  el.style.borderLeft = c === 0 ? edgeCss(s.borderLeft) : "";
}

/** Sets the workbook's default font on the grid (cells without a font of their own). */
let defaultFont = ["Calibri", 11];
export const getDefaultFont = () => defaultFont;

function applyDefaultFont(f) {
  defaultFont = f ?? ["Calibri", 11];
  grid.style.fontFamily = fontStack(f ? f[0] : "Calibri");
  grid.style.fontSize = `${f ? f[1] : 11}pt`;
}

/* ---------- column widths, row heights (GRD-FMT-011/012) ---------- */

const HEADER_PX = 44;
let dims = { defaultColWidth: 9.140625, defaultRowHeight: 15, cols: [], rows: [] };
const dimsListeners = [];

// Width in the file's unit (characters of the default font's maximum digit width, padding
// included) <-> pixels, with Calibri 11's 7-pixel digit (8.43 characters = 64 px).
const MDW = 7;
export const colPx = (w) => Math.trunc(((256 * w + Math.trunc(128 / MDW)) / 256) * MDW);
/** What the reference shows as the width: characters without padding (8.43). */
export const widthChars = (w) => Math.round((Math.max(0, colPx(w) - 5) / MDW) * 100) / 100;
export const charsToWidth = (ch) => (ch <= 0 ? 0 : Math.trunc(((ch * MDW + 5) / MDW) * 256) / 256);
export const pxToWidth = (px) => charsToWidth(Math.round((Math.max(0, px - 5) / MDW) * 100) / 100);
export const rowPx = (pt) => Math.round((pt * 4) / 3);
export const pxToPt = (px) => Math.round(px * 0.75 * 4) / 4;

export function getDims() {
  return dims;
}
/** Called after column widths or row heights change. */
export function onDims(fn) {
  dimsListeners.push(fn);
}
export const colDim = (c) => dims.cols.find((x) => x[0] === c);
export const rowDim = (r) => dims.rows.find((x) => x[0] === r);
export const colWidthPx = (c) => {
  const d = colDim(c);
  return d?.[2] ? 0 : colPx(d?.[1] ?? dims.defaultColWidth);
};

let dimsKey = "";

/* ---------- merged cells (GRD-FMT-009) ---------- */

let merges = []; // [r1, c1, r2, c2]

/** The merged area holding this cell ([r1, c1, r2, c2]) or null. */
export function mergeAt(r, c) {
  return merges.find((m) => r >= m[0] && r <= m[2] && c >= m[1] && c <= m[3]) ?? null;
}

/** A range grown until it holds whole merged areas (a selection never cuts one). */
function growToMerges(g) {
  let out = { ...g };
  for (let changed = true; changed; ) {
    changed = false;
    for (const m of merges) {
      if (m[0] > out.r2 || m[2] < out.r1 || m[1] > out.c2 || m[3] < out.c1) continue;
      const n = { r1: Math.min(out.r1, m[0]), c1: Math.min(out.c1, m[1]), r2: Math.max(out.r2, m[2]), c2: Math.max(out.c2, m[3]) };
      if (n.r1 !== out.r1 || n.c1 !== out.c1 || n.r2 !== out.r2 || n.c2 !== out.c2) {
        out = n;
        changed = true;
      }
    }
  }
  return out;
}

/** The cell reached moving by (dr, dc) from (r, c): out of a merged area from its far edge. */
function step(r, c, dr, dc) {
  const m = mergeAt(r, c);
  if (m) {
    if (dr > 0) r = m[2];
    if (dr < 0) r = m[0];
    if (dc > 0) c = m[3];
    if (dc < 0) c = m[1];
  }
  return [r + dr, c + dc];
}

/** Merged areas are drawn as one cell by the renderer. */
function applyMerges(list) {
  merges = list.map((m) => [...m]);
  // The active cell may now be inside an area: move it to the anchor.
  const m = mergeAt(sel.r, sel.c);
  if (m && (sel.r !== m[0] || sel.c !== m[1])) {
    sel.r = m[0];
    sel.c = m[1];
  }
}

/* ---------- the virtual grid: only the visible rows and columns are in the page ---------- */

/** Sizes along one axis: a default size and exceptions (hidden = 0), with positions found by
 *  binary search, so that a million rows cost nothing until they are shown. */
class Axis {
  constructor(def) {
    this.def = def;
    this.sizes = new Map();
    this.keys = [];
    this.prefix = [0];
  }
  reset(def, sizes) {
    this.def = def;
    this.sizes = sizes;
    this.keys = [...sizes.keys()].sort((a, b) => a - b);
    this.prefix = [0];
    for (const k of this.keys) this.prefix.push(this.prefix[this.prefix.length - 1] + (sizes.get(k) - def));
  }
  size(i) {
    return this.sizes.has(i) ? this.sizes.get(i) : this.def;
  }
  /** Start of line i (sum of the sizes before it). */
  pos(i) {
    let lo = 0;
    let hi = this.keys.length;
    while (lo < hi) {
      const mid = (lo + hi) >> 1;
      if (this.keys[mid] < i) lo = mid + 1;
      else hi = mid;
    }
    return i * this.def + this.prefix[lo];
  }
  /** The line at offset p. */
  index(p, max) {
    if (p <= 0) return 0;
    let lo = 0;
    let hi = max;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (this.pos(mid) <= p) lo = mid;
      else hi = mid - 1;
    }
    return lo;
  }
}

export const MAX_ROWS = 1048576;
export const MAX_COLS = 16384;
const BUFFER_ROWS = 6;
const BUFFER_COLS = 2;
const rowAxis = new Axis(20);
const colAxis = new Axis(64);
const measured = new Map(); // row -> height the content needs (rows without their own height)
let headH = 20; // height of the column header row
let rendered = { rows: [], cols: [] }; // what is in the page now
let rowEls = new Map(); // row -> <tr>
let colIdx = new Map(); // column -> index of its cell in a <tr>
let renderKey = "";
let areaAsked = null; // [r1, c1, r2, c2] the core computes overlays for
const renderListeners = [];

/** Called after the grid is drawn again or scrolled (overlays follow). */
export function onRender(fn) {
  renderListeners.push(fn);
}

/** The cell element at (r, c), when it is drawn. */
const td = (r, c) => {
  const tr = rowEls.get(r);
  const i = colIdx.get(c);
  return tr && i != null ? tr.cells[i] : undefined;
};

/** Row and column of a cell element of the grid (null for the gaps). */
export const cellPos = (el) => (el && el._c != null && el.parentElement?._r != null ? { r: el.parentElement._r, c: el._c } : null);

// WebKit cannot lay out a box taller or wider than about 33.5 million pixels (zoom included)
const PX_LIMIT = 32000000;
const rowLimit = () => Math.min(MAX_ROWS, rowAxis.index(PX_LIMIT / zoom - 100, MAX_ROWS));
const colLimit = () => Math.min(MAX_COLS, colAxis.index(PX_LIMIT / zoom - 100, MAX_COLS));

/** The extent that scrolls grows to hold the data, the selection and a margin. */
function growExtent(r, c) {
  let changed = false;
  const [rl, cl] = [rowLimit(), colLimit()];
  if (ROWS > rl) {
    ROWS = rl;
    changed = true;
  }
  if (COLS > cl) {
    COLS = cl;
    changed = true;
  }
  if (r + 50 > ROWS && ROWS < rl) {
    ROWS = Math.min(rl, Math.max(ROWS + 100, r + 100));
    changed = true;
  }
  if (c + 5 > COLS && COLS < cl) {
    COLS = Math.min(cl, Math.max(COLS + 10, c + 10));
    changed = true;
  }
  return changed;
}

function rebuildAxes() {
  const rs = new Map();
  for (const [r, size, hidden] of dims.rows) rs.set(r, hidden ? 0 : size != null ? rowPx(size) : Math.max(rowPx(dims.defaultRowHeight), measured.get(r) ?? 0));
  for (const [r, h] of measured) if (!rs.has(r) && h > rowPx(dims.defaultRowHeight)) rs.set(r, h);
  rowAxis.reset(rowPx(dims.defaultRowHeight), rs);
  const cs = new Map();
  for (const [c, size, hidden] of dims.cols) cs.set(c, hidden ? 0 : colPx(size ?? dims.defaultColWidth));
  colAxis.reset(colPx(dims.defaultColWidth), cs);
}

/** Lines first..last that are not hidden. */
function visible(axis, first, last) {
  const out = [];
  for (let i = first; i <= last; i++) if (axis.size(i) > 0) out.push(i);
  return out;
}

/** Draws the rows and columns in view (plus a margin and the frozen ones). */
function renderWindow(force = false) {
  if (!grid) return;
  const wrap = grid.parentElement;
  const z = zoom;
  const [fr, fc] = freeze ?? [0, 0];
  const top = wrap.scrollTop / z;
  const left = wrap.scrollLeft / z;
  const viewH = wrap.clientHeight / z;
  const viewW = wrap.clientWidth / z;
  // Scrolling near the end of the extent makes room further on
  const lastRowSeen = rowAxis.index(top + viewH, MAX_ROWS - 1);
  const lastColSeen = colAxis.index(left + viewW, MAX_COLS - 1);
  growExtent(lastRowSeen, lastColSeen);
  const r0 = Math.max(fr, rowAxis.index(Math.max(0, top - headH + rowAxis.pos(fr)), ROWS - 1) - BUFFER_ROWS);
  const r1 = Math.min(ROWS - 1, lastRowSeen + BUFFER_ROWS);
  const c0 = Math.max(fc, colAxis.index(Math.max(0, left - HEADER_PX + colAxis.pos(fc)), COLS - 1) - BUFFER_COLS);
  const c1 = Math.min(COLS - 1, lastColSeen + BUFFER_COLS);
  const key = [r0, r1, c0, c1, fr, fc, ROWS, COLS].join(",");
  if (!force && key === renderKey) {
    renderListeners.forEach((fn) => fn());
    return;
  }
  renderKey = key;
  const frozenRows = visible(rowAxis, 0, fr - 1);
  const frozenCols = visible(colAxis, 0, fc - 1);
  const rows = visible(rowAxis, r0, r1);
  const cols = visible(colAxis, c0, c1);
  const allCols = [...frozenCols, ...cols];
  const gapLeft = colAxis.pos(c0) - colAxis.pos(fc);
  const gapRight = Math.max(0, colAxis.pos(COLS) - colAxis.pos(c1 + 1));
  const gapTop = rowAxis.pos(r0) - rowAxis.pos(fr);
  const gapBottom = Math.max(0, rowAxis.pos(ROWS) - rowAxis.pos(r1 + 1));
  const lastFrozenRow = frozenRows[frozenRows.length - 1];
  const lastFrozenCol = frozenCols[frozenCols.length - 1];
  const stickyCol = (c) => `position:sticky;left:${HEADER_PX + colAxis.pos(c)}px;z-index:2;background-color:var(--fill,#fff)`;
  const h = [];
  h.push(`<colgroup><col style="width:${HEADER_PX}px">`);
  for (const c of frozenCols) h.push(`<col style="width:${colAxis.size(c)}px">`);
  h.push(`<col style="width:${gapLeft}px">`);
  for (const c of cols) h.push(`<col style="width:${colAxis.size(c)}px">`);
  h.push(`<col style="width:${gapRight}px"></colgroup>`);
  // Header row
  const head = (c, frozen) => `<th data-c="${c}"${c > 0 && colAxis.size(c - 1) === 0 ? ' class="after-hidden"' : ""}${frozen ? ` style="left:${HEADER_PX + colAxis.pos(c)}px;z-index:5"` : ""}>${colName(c)}</th>`;
  h.push(`<tr><th class="corner"></th>`);
  for (const c of frozenCols) h.push(head(c, true));
  h.push(`<th class="gap"></th>`);
  for (const c of cols) h.push(head(c, false));
  h.push(`<th class="gap"></th></tr>`);
  const cellsHtml = (r, frozenRow) => {
    const out = [];
    const rowSticky = frozenRow ? `position:sticky;top:${headH + rowAxis.pos(r)}px;z-index:2;background-color:var(--fill,#fff)` : "";
    const cls = (c) => {
      const k = [];
      if (frozenRow && r === lastFrozenRow) k.push("frz-b");
      if (c === lastFrozenCol) k.push("frz-r");
      return k.length ? ` class="${k.join(" ")}"` : "";
    };
    for (const c of frozenCols) out.push(`<td${cls(c)} style="${stickyCol(c)}${frozenRow ? ";top:" + (headH + rowAxis.pos(r)) + "px;z-index:3" : ""}"></td>`);
    out.push(`<td class="gap"></td>`);
    for (const c of cols) out.push(frozenRow ? `<td${cls(c)} style="${rowSticky}"></td>` : "<td></td>");
    out.push(`<td class="gap"></td>`);
    return out.join("");
  };
  const rowHead = (r, frozenRow) =>
    `<th class="row${r > 0 && rowAxis.size(r - 1) === 0 ? " after-hidden" : ""}" data-r="${r}"${frozenRow ? ` style="top:${headH + rowAxis.pos(r)}px;z-index:5"` : ""}>${r + 1}</th>`;
  const rowStyle = (r) => {
    const own = dims.rows.find((x) => x[0] === r);
    return own?.[1] != null ? ` style="height:${rowPx(own[1])}px"` : "";
  };
  for (const r of frozenRows) h.push(`<tr${rowStyle(r)}>${rowHead(r, true)}${cellsHtml(r, true)}</tr>`);
  const gapRow = (px) => (px > 0 ? `<tr class="gap-row" style="height:${px}px"><th class="row gap"></th><td class="gap" colspan="${allCols.length + 2}"></td></tr>` : "");
  h.push(gapRow(gapTop));
  for (const r of rows) h.push(`<tr${rowStyle(r)}>${rowHead(r, false)}${cellsHtml(r, false)}</tr>`);
  h.push(gapRow(gapBottom));
  grid.innerHTML = h.join("");
  grid.style.width = `${HEADER_PX + colAxis.pos(COLS)}px`;
  grid.classList.toggle("frozen", Boolean(freeze));
  // Index the drawn cells
  rowEls = new Map();
  colIdx = new Map();
  frozenCols.forEach((c, i) => colIdx.set(c, 1 + i));
  cols.forEach((c, i) => colIdx.set(c, 2 + frozenCols.length + i));
  for (const tr of grid.rows) {
    const th = tr.cells[0];
    if (!th?.dataset.r) continue;
    const r = Number(th.dataset.r);
    tr._r = r;
    rowEls.set(r, tr);
    for (const [c, i] of colIdx) tr.cells[i]._c = c;
  }
  rendered = { rows: [...frozenRows, ...rows], cols: allCols };
  // Merged areas whose cells are all drawn are drawn as one cell
  for (const m of merges) {
    const anchor = td(m[0], m[1]);
    if (!anchor) continue;
    const rIn = rendered.rows.filter((r) => r >= m[0] && r <= m[2]);
    const cIn = rendered.cols.filter((c) => c >= m[1] && c <= m[3]);
    const whole = rIn.length === visible(rowAxis, m[0], m[2]).length && cIn.length === visible(colAxis, m[1], m[3]).length;
    if (!whole) continue;
    anchor.colSpan = cIn.length;
    anchor.rowSpan = rIn.length;
    for (const r of rIn) for (const c of cIn) if (r !== m[0] || c !== m[1]) td(r, c)?.classList.add("covered");
  }
  // Paint what is known about the drawn cells
  for (const r of rendered.rows) {
    for (const c of rendered.cols) {
      const k = `${r},${c}`;
      const v = cells.get(k);
      if (v || cfMap.has(k) || tableMap.has(k)) paint(v ?? blankView(r, c), true);
    }
  }
  fitPending();
  paintSelection(getRange());
  // Rows that grew with their content (wrapped text, large fonts) are measured
  let grew = false;
  for (const r of rows) {
    if (dims.rows.some((x) => x[0] === r && x[1] != null)) continue;
    const tr = rowEls.get(r);
    const hpx = Math.round(tr.getBoundingClientRect().height / z);
    const known = rowAxis.size(r);
    if (hpx > 0 && Math.abs(hpx - known) > 1) {
      if (hpx <= rowPx(dims.defaultRowHeight)) measured.delete(r);
      else measured.set(r, hpx);
      grew = true;
    }
  }
  const headerRow = grid.rows[0];
  if (headerRow) headH = Math.max(14, Math.round(headerRow.getBoundingClientRect().height / z)) || headH;
  // Keyboard moves scroll cells out from under the frozen part
  wrap.style.scrollPaddingTop = freeze ? `${(headH + rowAxis.pos(fr)) * z}px` : "";
  wrap.style.scrollPaddingLeft = freeze ? `${(HEADER_PX + colAxis.pos(fc)) * z}px` : "";
  if (grew) {
    rebuildAxes();
    renderKey = "";
    requestAnimationFrame(() => renderWindow(true));
  }
  askArea();
  renderListeners.forEach((fn) => fn());
}

/** The core works out conditional formats and table looks for the area in view (and around
 *  it): asked again when the view leaves it. */
function askArea() {
  const rs = rendered.rows;
  const cs = rendered.cols;
  if (!rs.length || !cs.length) return;
  const [r1, r2, c1, c2] = [rs[0], rs[rs.length - 1], cs[0], cs[cs.length - 1]];
  const a = areaAsked;
  if (a && r1 >= a[0] && r2 <= a[2] && c1 >= a[1] && c2 <= a[3]) return;
  const want = [Math.max(0, r1 - 100), Math.max(0, c1 - 20), r2 + 200, c2 + 40];
  areaAsked = want;
  backend
    .tableViewArea(...want)
    .then((o) => {
      const changed = [...takeCf(o.cf), ...takeTables(o.tableCells)];
      for (const k of changed) {
        const [r, c] = k.split(",").map(Number);
        if (td(r, c)) paint(cells.get(k) ?? blankView(r, c));
      }
    })
    .catch(() => {});
}

let scrollQueued = false;
function onScroll() {
  if (scrollQueued) return;
  scrollQueued = true;
  requestAnimationFrame(() => {
    scrollQueued = false;
    renderWindow();
  });
}

/** Where cells r1:c1…r2:c2 are inside the scrolling grid, as shown (zoom included), from the
 *  sizes alone: for outlines and objects over the grid. Frozen cells stay where they stick. */
export function rangeBox(r1, c1, r2, c2) {
  const wrap = grid.parentElement;
  const z = zoom;
  const [fr, fc] = freeze ?? [0, 0];
  let x = (HEADER_PX + colAxis.pos(c1)) * z;
  let y = (headH + rowAxis.pos(r1)) * z;
  const w = (colAxis.pos(c2 + 1) - colAxis.pos(c1)) * z;
  const h = (rowAxis.pos(r2 + 1) - rowAxis.pos(r1)) * z;
  if (r1 < fr) y += wrap.scrollTop;
  if (c1 < fc) x += wrap.scrollLeft;
  return { left: x, top: y, width: w, height: h };
}

/** The cell at a point of the scrolling grid (content coordinates, zoom included), with the
 *  offset inside it in sheet pixels. */
export function cellAtPoint(x, y) {
  const z = zoom;
  const r = rowAxis.index(y / z - headH, MAX_ROWS - 1);
  const c = colAxis.index(x / z - HEADER_PX, MAX_COLS - 1);
  return { r, c, dx: Math.max(0, x / z - HEADER_PX - colAxis.pos(c)), dy: Math.max(0, y / z - headH - rowAxis.pos(r)) };
}

/** Sizes of lines in sheet pixels (for print, charts…). */
export const rowHeightPx = (r) => rowAxis.size(r);
export const colWidthOf = (c) => colAxis.size(c);

/** Scrolls so that cell (r, c) is in view (not under the frozen part). */
function scrollToCell(r, c) {
  const wrap = grid.parentElement;
  const z = zoom;
  const [fr, fc] = freeze ?? [0, 0];
  const topFixed = (headH + rowAxis.pos(fr)) * z;
  const leftFixed = (HEADER_PX + colAxis.pos(fc)) * z;
  if (r >= fr) {
    const y = (headH + rowAxis.pos(r)) * z;
    const hgt = rowAxis.size(r) * z;
    if (y < wrap.scrollTop + topFixed) wrap.scrollTop = Math.max(0, y - topFixed);
    else if (y + hgt > wrap.scrollTop + wrap.clientHeight) wrap.scrollTop = y + hgt - wrap.clientHeight;
  }
  if (c >= fc) {
    const x = (HEADER_PX + colAxis.pos(c)) * z;
    const wid = colAxis.size(c) * z;
    if (x < wrap.scrollLeft + leftFixed) wrap.scrollLeft = Math.max(0, x - leftFixed);
    else if (x + wid > wrap.scrollLeft + wrap.clientWidth) wrap.scrollLeft = x + wid - wrap.clientWidth;
  }
  renderWindow();
}

function applyDims(d) {
  // Every update carries the dimensions; redo the layout only when they changed.
  const key = JSON.stringify(d);
  if (key === dimsKey) return;
  dimsKey = key;
  dims = d;
  grid.style.setProperty("--row-h", `${rowPx(d.defaultRowHeight)}px`);
  applyMerges(d.merges ?? []);
  rebuildAxes();
  for (const [r] of d.rows) measured.delete(r);
  renderWindow(true);
  // Every number may now fit, or not
  for (const key of cells.keys()) fitQueue.add(key);
  dimsListeners.forEach((fn) => fn(d));
}

/* Text overflowing into empty neighbours; numbers too wide show ### (GRD-CEL). */
const fitQueue = new Set();

function isEmptyAt(r, c) {
  const v = cells.get(`${r},${c}`);
  return !v || (v.kind === "empty" && v.input === "");
}

function updateSpill(r, c) {
  const el = td(r, c);
  const v = cells.get(`${r},${c}`);
  if (!el) return;
  const s = v?.style ?? {};
  const spill = v && v.kind === "text" && !s.wrap && (!s.hAlign || s.hAlign === "left") && isEmptyAt(r, c + 1) && !mergeAt(r, c) && !mergeAt(r, c + 1);
  el.classList.toggle("spill", Boolean(spill));
}

/** Numbers and dates wider than their column show #### instead of a cut value. */
function fitPending() {
  if (!fitQueue.size) return;
  const todo = [...fitQueue];
  fitQueue.clear();
  const els = [];
  for (const key of todo) {
    const v = cells.get(key);
    const [r, c] = key.split(",").map(Number);
    const el = td(r, c);
    if (!el || !v) continue;
    if (el.dataset.hashed) {
      el.textContent = effective(v).display;
      delete el.dataset.hashed;
      decorators.forEach((fn) => fn(r, c, el));
    }
    if (v.kind === "number") els.push(el);
  }
  // Read all widths first, then write: one layout pass
  const tooWide = els.filter((el) => el.offsetParent && el.scrollWidth > el.clientWidth + 1);
  for (const el of tooWide) {
    const n = Math.max(1, Math.floor(el.clientWidth / 8));
    el.textContent = "#".repeat(n);
    el.dataset.hashed = "1";
    const p = cellPos(el);
    if (p) decorators.forEach((fn) => fn(p.r, p.c, el));
  }
}

function paint(stored) {
  const key = `${stored.row},${stored.col}`;
  if (stored.kind === "empty" && stored.input === "" && !stored.style) cells.delete(key);
  else cells.set(key, stored);
  const el = td(stored.row, stored.col);
  if (!el) return;
  const view = effective(stored);
  el.textContent = view.display;
  el.className = `k-${view.kind}`;
  // Keep the merged-area state: a cell covered by a merge stays hidden when redrawn.
  const m = mergeAt(view.row, view.col);
  if (m) el.classList.add(m[0] === view.row && m[1] === view.col ? "merged" : "covered");
  delete el.dataset.hashed;
  applyStyle(el, view);
  fitQueue.add(key);
  updateSpill(view.row, view.col);
  if (view.col > 0) updateSpill(view.row, view.col - 1);
  paintBorders(view.row, view.col);
  if (view.row > 0) paintBorders(view.row - 1, view.col);
  if (view.col > 0) paintBorders(view.row, view.col - 1);
  el.classList.add(...rangeClasses(view.row, view.col, getRange()));
  if (view.row === sel.r && view.col === sel.c) {
    el.classList.add("sel");
    if (!editing) $("formula").value = stored.input;
  }
  decorators.forEach((fn) => fn(view.row, view.col, el));
}

/* ---------- hooks for other modules ---------- */

const decorators = [];
const updateListeners = [];

/** `fn(r, c, td)` runs after a cell is drawn (the AutoFilter adds its buttons). */
export function addCellDecorator(fn) {
  decorators.push(fn);
}

/** Draws a cell again as the core last sent it. */
export function repaint(r, c) {
  if (!td(r, c)) return;
  paint(cells.get(`${r},${c}`) ?? blankView(r, c));
}

let lastUpdate = null;

/** Called with every update from the core, after it is shown (at once with the last one). */
export function onUpdate(fn) {
  updateListeners.push(fn);
  if (lastUpdate) fn(lastUpdate);
}

/* ---------- frozen panes (GRD-DAT-015) ---------- */

let freeze = null; // [rows, cols] or null

export const getFreeze = () => freeze;

/** Freezes the rows above and the columns left of a cell (null or [0, 0] unfreezes). */
export function applyFreeze(f) {
  freeze = f && (f[0] > 0 || f[1] > 0) ? [Math.min(f[0], MAX_ROWS - 1), Math.min(f[1], MAX_COLS - 1)] : null;
  renderWindow(true);
}

/** Shows cells changed by the core (edits, formats, clearing). An update marked `full`
 *  holds a whole sheet (another sheet shown, sheets changed): everything is redrawn. */
export function applyUpdate(update) {
  if (update.full) {
    showWholeSheet(update);
    return;
  }
  applyCells(update);
}

function applyCells(update) {
  if ("zoom" in update && update.zoom / 100 !== zoom) applyZoom(update.zoom);
  if ("defaultFont" in update) applyDefaultFont(update.defaultFont);
  if (update.dims) applyDims(update.dims);
  const cfChanged = takeCf(update.cf);
  if ("tableCells" in update) cfChanged.push(...takeTables(update.tableCells));
  update.cells.forEach(paint);
  const painted = new Set(update.cells.map((v) => `${v.row},${v.col}`));
  for (const k of cfChanged) {
    if (painted.has(k)) continue;
    const [r, c] = k.split(",").map(Number);
    paint(cells.get(k) ?? blankView(r, c));
  }
  fitPending();
  if ("freeze" in update) {
    const f = update.freeze && (update.freeze[0] > 0 || update.freeze[1] > 0) ? update.freeze : null;
    if (JSON.stringify(f) !== JSON.stringify(freeze)) {
      freeze = f;
      renderWindow(true);
    }
  }
  showCircular(update.circular);
  refreshStats();
  if (update.history) historyListeners.forEach((fn) => fn(update.history));
  lastUpdate = update;
  updateListeners.forEach((fn) => fn(update));
}

/** Called with {undo, redo} (labels or null) after every change from the core. */
export function onHistory(fn) {
  historyListeners.push(fn);
}

export function isEditing() {
  return Boolean(editing);
}

/** Selects a range, active cell at its top-left (after paste, undo, redo). */
export function selectRange(r1, c1, r2, c2, scroll = true) {
  select(r1, c1, false, scroll);
  if (r2 !== r1 || c2 !== c1) select(r2, c2, true, scroll);
}

/** The known cells of a column (for AutoFit). */
export function cellsOfColumn(c) {
  const out = [];
  for (const v of cells.values()) if (v.col === c) out.push(v);
  return out;
}

/** What the core sent for a cell (null when empty). */
export function cellView(r, c) {
  return cells.get(`${r},${c}`) ?? null;
}

/** Shows (range) or removes (null) the moving dashed outline of copied cells. */
export function setMarquee(g) {
  marquee?.el.remove();
  marquee = null;
  if (!g) return;
  const el = document.createElement("div");
  el.className = "marquee";
  placeBox(el, g);
  grid.parentElement.append(el);
  marquee = { g, el, sheet: activeSheet };
}

/** Puts an element over cells g (geometry, zoom and frozen panes included). */
function placeBox(el, g) {
  const b = rangeBox(g.r1, g.c1, Math.min(g.r2, ROWS - 1), Math.min(g.c2, COLS - 1));
  Object.assign(el.style, { left: `${b.left}px`, top: `${b.top}px`, width: `${b.width}px`, height: `${b.height}px` });
}

/** Where cells a…b are inside the scrolling card, as shown (zoom included): for outlines
 *  drawn over the grid. */
export function boxOf(a, b = a) {
  const wrap = grid.parentElement;
  const base = wrap.getBoundingClientRect();
  const ra = a.getBoundingClientRect();
  const rb = b.getBoundingClientRect();
  return {
    left: `${ra.left - base.left + wrap.scrollLeft}px`,
    top: `${ra.top - base.top + wrap.scrollTop}px`,
    width: `${rb.right - ra.left}px`,
    height: `${rb.bottom - ra.top}px`,
  };
}

/** The cell element at (r, c), for overlays (null outside the grid). */
export const cellElement = (r, c) => td(r, c) ?? null;

export const getZoom = () => zoom;

/** Called with the zoom (1 = 100 %) whenever it changes. */
export function onZoom(fn) {
  zoomListeners.push(fn);
}

/** Shows the sheet at `percent` (10–400). */
export function applyZoom(percent) {
  const z = Math.max(10, Math.min(400, Math.round(percent))) / 100;
  if (z === zoom && grid.style.zoom) return;
  zoom = z;
  grid.style.zoom = String(z);
  renderWindow(true);
  if (marquee) placeBox(marquee.el, marquee.g);
  zoomListeners.forEach((fn) => fn(z));
}

export function hasMarquee() {
  return Boolean(marquee);
}

/** The selected range, top-left to bottom-right. */
export function getRange() {
  return growToMerges({ r1: Math.min(sel.r, ext.r), c1: Math.min(sel.c, ext.c), r2: Math.max(sel.r, ext.r), c2: Math.max(sel.c, ext.c) });
}

export function getActive() {
  return { row: sel.r, col: sel.c };
}

/** Called with the selected range when a mouse selection ends (Format Painter). */
export function onSelectionEnd(fn) {
  selectionEndListeners.push(fn);
}

/** Called with the active cell whenever the selection changes. */
export function onSelectionChange(fn) {
  selectionListeners.push(fn);
}

/** Called with the active cell once the selection has stopped moving for a moment (work that
 *  asks the core, such as the ribbon's state: not on every cell of a held arrow key). */
export function onSelectionSettled(fn, ms = 80) {
  let timer = null;
  selectionListeners.push((cell) => {
    clearTimeout(timer);
    timer = setTimeout(() => fn(getActive()), ms);
  });
}

/** Count, sum and average of a multi-cell selection, in the status bar. */
async function refreshStats() {
  const g = getRange();
  const el = $("status-stats");
  if (!el) return;
  if (g.r1 === g.r2 && g.c1 === g.c2) {
    el.textContent = "";
    return;
  }
  const s = await backend.tableStats(g.r1, g.c1, g.r2, g.c2).catch(() => null);
  if (!s || s.count < 2) {
    el.textContent = "";
    return;
  }
  const parts = [];
  if (s.average != null) parts.push(t("status.average", { n: s.average }));
  parts.push(t("status.count", { n: s.count }));
  if (s.numbers) parts.push(t("status.sum", { n: s.sum }));
  el.textContent = parts.join("   ");
}

function showCircular(list) {
  grid.querySelectorAll("td.circ").forEach((x) => x.classList.remove("circ"));
  for (const a of list) {
    const m = /^([A-Z]+)(\d+)$/.exec(a);
    if (!m) continue;
    let c = 0;
    for (const ch of m[1]) c = c * 26 + (ch.charCodeAt(0) - 64);
    td(Number(m[2]) - 1, c - 1)?.classList.add("circ");
  }
  setStatus(list.length ? t("status.circular", { cells: list.join(", ") }) : null);
}

/** Moves the active cell, or with `extend` the other corner of the range. */
function select(r, c, extend = false, scroll = true, force = false) {
  r = Math.max(0, Math.min(rowLimit() - 1, r));
  c = Math.max(0, Math.min(colLimit() - 1, c));
  if (growExtent(r, c)) renderKey = "";
  const before = getRange();
  if (!extend) {
    const m = mergeAt(r, c);
    if (m) [r, c] = [m[0], m[1]];
  }
  if (extend) {
    ext.r = r;
    ext.c = c;
  } else {
    sel.r = ext.r = r;
    sel.c = ext.c = c;
  }
  const g = getRange();
  if (!force && !extend && before.r1 === g.r1 && before.c1 === g.c1 && before.r2 === g.r2 && before.c2 === g.c2 && td(r, c)?.classList.contains("sel")) {
    return; // unchanged (mouse moving inside the same cell)
  }
  if (scroll) scrollToCell(r, c);
  else if (!renderKey) renderWindow();
  paintSelection(g);
  const multi = g.r1 !== g.r2 || g.c1 !== g.c2;
  $("name-box").value = multi && dragging ? `${g.r2 - g.r1 + 1}R × ${g.c2 - g.c1 + 1}C` : addr(sel.r, sel.c);
  $("formula").value = cells.get(`${sel.r},${sel.c}`)?.input ?? "";
  log.trace(`select ${multi ? `${addr(g.r1, g.c1)}:${addr(g.r2, g.c2)}` : addr(sel.r, sel.c)}`);
  refreshStats();
  selectionListeners.forEach((fn) => fn({ row: sel.r, col: sel.c }));
}

const RANGE_CLASSES = ["sel", "in-range", "edge-t", "edge-b", "edge-l", "edge-r"];

/** Classes a cell needs inside a multi-cell range: tint, plus the edges of the range border. */
function rangeClasses(r, c, g) {
  if (g.r1 === g.r2 && g.c1 === g.c2) return [];
  if (r < g.r1 || r > g.r2 || c < g.c1 || c > g.c2) return [];
  const m = mergeAt(r, c);
  if (m && m[0] === g.r1 && m[1] === g.c1 && m[2] === g.r2 && m[3] === g.c2) return []; // just one merged cell
  const [r2, c2] = m ? [m[2], m[3]] : [r, c];
  const out = ["in-range"];
  if (r === g.r1) out.push("edge-t");
  if (r2 === g.r2) out.push("edge-b");
  if (c === g.c1) out.push("edge-l");
  if (c2 === g.c2) out.push("edge-r");
  return out;
}

function paintSelection(g) {
  if (!grid) return;
  grid.querySelectorAll("td.sel, td.in-range").forEach((x) => x.classList.remove(...RANGE_CLASSES));
  grid.querySelectorAll("th.hl").forEach((h) => h.classList.remove("hl"));
  for (const r of rendered.rows) {
    if (r < g.r1 || r > g.r2) continue;
    rowEls.get(r)?.cells[0]?.classList.add("hl");
    for (const c of rendered.cols) {
      if (c < g.c1 || c > g.c2) continue;
      const cls = rangeClasses(r, c, g);
      if (cls.length) td(r, c)?.classList.add(...cls);
    }
  }
  for (const c of rendered.cols) if (c >= g.c1 && c <= g.c2) grid.querySelector(`th[data-c="${c}"]`)?.classList.add("hl");
  td(sel.r, sel.c)?.classList.add("sel");
}

/* ---------- editing ---------- */

function startEdit(initial, from = "cell") {
  editing = { r: sel.r, c: sel.c, from };
  const current = cells.get(`${sel.r},${sel.c}`)?.input ?? "";
  const value = initial ?? current;
  if (from === "cell") {
    if (!td(sel.r, sel.c)) scrollToCell(sel.r, sel.c);
    const el = td(sel.r, sel.c);
    const wrap = grid.parentElement;
    const rect = el.getBoundingClientRect();
    const base = wrap.getBoundingClientRect();
    Object.assign(editor.style, {
      display: "block",
      left: `${rect.left - base.left + wrap.scrollLeft}px`,
      top: `${rect.top - base.top + wrap.scrollTop}px`,
      minWidth: `${rect.width}px`,
      height: `${rect.height}px`,
    });
    const cs = getComputedStyle(el);
    // The editor is not inside the zoomed table: its text is scaled by hand
    Object.assign(editor.style, { fontFamily: cs.fontFamily, fontSize: `${parseFloat(cs.fontSize) * zoom}px`, fontWeight: cs.fontWeight, fontStyle: cs.fontStyle });
    editor.value = value;
    editor.focus();
    editor.setSelectionRange(value.length, value.length);
  }
  $("formula").value = value;
  setStatus(t("status.edit"));
}

function endEdit() {
  editing = null;
  editor.style.display = "none";
  setStatus(null);
}

/** Sends the entry to the engine; on a syntax error the editor stays open (as in the reference). */
async function commit(text, move, force = false) {
  const { r, c } = editing;
  try {
    const update = await backend.tableSet(r, c, text, force);
    endEdit();
    applyUpdate(update);
    onEdited();
    if (move) select(...step(r, c, move[0], move[1]));
    grid.parentElement.focus();
  } catch (e) {
    const msg = String(e);
    // Data validation (GRD-DAT-012): the rule's alert decides
    if (msg.startsWith("INVALID:")) {
      const field = editing.from === "cell" ? editor : $("formula");
      const choice = await invalidHandler(JSON.parse(msg.slice(8)));
      if (!editing) return;
      if (choice === "accept") return commit(text, move, true);
      if (choice === "cancel") return cancel();
      field.focus();
      field.select();
      return;
    }
    setStatus(t("table.formula.error", { msg }), true);
    (editing.from === "cell" ? editor : $("formula")).focus();
  }
}

let invalidHandler = async () => "retry";

let pickMode = false;
/** While a dialog lets the user pick cells, clicks on the grid do not end the entry. */
export function setPickMode(on) {
  pickMode = on;
}

/** `fn(refusal)` resolves with "retry", "accept" or "cancel" for an entry a rule refuses. */
export function onInvalidEntry(fn) {
  invalidHandler = fn;
}

/** The field being typed in (cell editor or formula bar), or null. */
function entryField() {
  return editing ? (editing.from === "cell" ? editor : $("formula")) : null;
}

/** Puts text where the user is typing (at the caret), or starts typing "=" + text in the
 *  active cell. `commitNow` enters it at once when no entry was open. */
export async function insertIntoEntry(text, commitNow = false) {
  let field = entryField();
  if (!field) {
    startEdit(`=${text}`);
    if (commitNow) return commit(editor.value, null);
    return;
  }
  const v = field.value;
  if (!v) {
    field.value = `=${text}`;
  } else {
    const a = field.selectionStart ?? v.length;
    const b = field.selectionEnd ?? a;
    field.value = v.slice(0, a) + text + v.slice(b);
    field.setSelectionRange(a + text.length, a + text.length);
  }
  (field === editor ? $("formula") : editor).value = field.value;
  field.focus();
}

/** The text being typed, or null when no entry is open. */
export const entryText = () => entryField()?.value ?? null;

function cancel() {
  endEdit();
  $("formula").value = cells.get(`${sel.r},${sel.c}`)?.input ?? "";
  grid.parentElement.focus();
}

function moveFor(e) {
  if (e.key === "Enter") return e.shiftKey ? [-1, 0] : [1, 0];
  if (e.key === "Tab") return e.shiftKey ? [0, -1] : [0, 1];
  return null;
}

function onEditorKey(e) {
  const move = moveFor(e);
  if (move) {
    // Stop here: the grid's own key handler must not move the selection a second time.
    e.preventDefault();
    e.stopPropagation();
    commit(e.target.value, move);
  } else if (e.key === "Escape") {
    e.preventDefault();
    e.stopPropagation();
    cancel();
  }
}

const hasData = (r, c) => Boolean(cells.get(`${r},${c}`)?.input);

/** Ctrl+arrow: from a filled cell with a filled neighbour, to the last filled cell of the
 *  run; otherwise to the next filled cell, or the edge of the grid. */
function dataEdge(r, c, dr, dc) {
  const inside = (y, x) => y >= 0 && y < MAX_ROWS && x >= 0 && x < MAX_COLS;
  let [y, x] = [r + dr, c + dc];
  if (!inside(y, x)) return [r, c];
  if (hasData(r, c) && hasData(y, x)) {
    while (inside(y + dr, x + dc) && hasData(y + dr, x + dc)) [y, x] = [y + dr, x + dc];
    return [y, x];
  }
  while (inside(y, x) && !hasData(y, x)) {
    if (!inside(y + dr, x + dc)) return [y, x];
    [y, x] = [y + dr, x + dc];
  }
  return [y, x];
}

/** Ctrl+End: the last row and column that hold something. */
function lastUsed() {
  let r = 0;
  let c = 0;
  for (const [k, v] of cells) {
    if (!v.input && !v.style) continue;
    const [y, x] = k.split(",").map(Number);
    r = Math.max(r, y);
    c = Math.max(c, x);
  }
  return [r, c];
}

/** Rows (columns) that fit in the visible part of the grid: one screen for PgUp/PgDn. */
function pageRows() {
  const h = rowAxis.def * zoom || 20;
  return Math.max(1, Math.floor(grid.parentElement.clientHeight / h) - 2);
}
function pageCols() {
  const w = colAxis.def * zoom || 64;
  return Math.max(1, Math.floor(grid.parentElement.clientWidth / w) - 1);
}

function onGridKey(e) {
  if (editing) return;
  const arrows = { ArrowUp: [-1, 0], ArrowDown: [1, 0], ArrowLeft: [0, -1], ArrowRight: [0, 1] };
  const move = arrows[e.key] ?? moveFor(e);
  if (move) {
    e.preventDefault();
    // Shift+arrows extend the range; Enter/Tab and plain arrows move the active cell.
    const extend = e.shiftKey && Boolean(arrows[e.key]);
    const from = extend ? ext : sel;
    if (e.ctrlKey && arrows[e.key]) {
      // To the edge of the data region (GRD-CEL-007)
      select(...dataEdge(from.r, from.c, move[0], move[1]), extend);
    } else if (extend) {
      // From the corner of the (merge-grown) range opposite the active cell, so that a
      // merged area is stepped over instead of swallowing the move.
      const g = getRange();
      const corner = [sel.r === g.r1 ? g.r2 : g.r1, sel.c === g.c1 ? g.c2 : g.c1];
      const [r, c] = mergeAt(...corner) ? step(...corner, move[0], move[1]) : [corner[0] + move[0], corner[1] + move[1]];
      select(r, c, true);
    } else {
      select(...step(from.r, from.c, move[0], move[1]));
    }
  } else if (e.key === "F2") {
    e.preventDefault();
    startEdit(null);
  } else if (e.key === "Delete") {
    e.preventDefault();
    clearSelection();
  } else if (e.key === "Backspace") {
    e.preventDefault();
    startEdit("");
  } else if (e.key === "Home" && e.ctrlKey) {
    e.preventDefault();
    select(0, 0, e.shiftKey);
  } else if (e.key === "Home") {
    e.preventDefault();
    select((e.shiftKey ? ext : sel).r, 0, e.shiftKey);
  } else if (e.key === "End" && e.ctrlKey) {
    e.preventDefault();
    select(...lastUsed(), e.shiftKey);
  } else if (e.key === "PageDown" || e.key === "PageUp") {
    if (e.ctrlKey) return; // sheets
    e.preventDefault();
    const from = e.shiftKey ? ext : sel;
    const d = e.key === "PageDown" ? 1 : -1;
    if (e.altKey) select(from.r, from.c + d * pageCols(), e.shiftKey);
    else select(from.r + d * pageRows(), from.c, e.shiftKey);
  } else if (e.key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey) {
    e.preventDefault();
    startEdit(e.key);
  }
}

async function clearSelection() {
  const g = getRange();
  try {
    applyUpdate(await backend.tableClear(g.r1, g.c1, g.r2, g.c2));
    $("formula").value = "";
    onEdited();
  } catch (e) {
    setStatus(String(e), true);
  }
}

/** Confirms a cell edit still open (before saving). Returns false if the entry is invalid. */
export async function commitPending() {
  if (!editing) return true;
  await commit(editing.from === "cell" ? editor.value : $("formula").value, null);
  return !editing;
}

/** Called with (tabs, active id) when the sheets change or another sheet is shown. */
export function onSheets(fn) {
  sheetsListeners.push(fn);
}

export function getSheets() {
  return { sheets, active: activeSheet };
}

/** Empties the grid before another sheet is drawn. */
function clearGrid() {
  cells.clear();
  cfMap = new Map();
  tableMap = new Map();
  measured.clear();
  areaAsked = null;
  ROWS = 200;
  COLS = 26;
  renderKey = "";
}

function showWholeSheet(update) {
  if (editing) endEdit();
  const changed = update.active !== activeSheet;
  if (changed && activeSheet != null) sheetSelection.set(activeSheet, { r: sel.r, c: sel.c, er: ext.r, ec: ext.c });
  clearGrid();
  // The selection of the sheet shown, before the cells are painted with it
  const back = changed ? sheetSelection.get(update.active) : null;
  if (changed) {
    sel.r = back?.r ?? 0;
    sel.c = back?.c ?? 0;
    ext.r = back?.er ?? sel.r;
    ext.c = back?.ec ?? sel.c;
  }
  activeSheet = update.active;
  sheets = update.sheets ?? [];
  // The scrolling extent holds the sheet's data
  for (const v of update.cells) growExtent(v.row, v.col);
  for (const ch of update.charts ?? []) growExtent(ch.anchor.r2, ch.anchor.c2);
  applyCells(update);
  renderWindow(true);
  // The outline of copied cells belongs to the sheet they were copied on.
  if (marquee) marquee.el.style.display = marquee.sheet === activeSheet ? "" : "none";
  const [r, c, er, ec] = [sel.r, sel.c, ext.r, ext.c];
  select(r, c, false, true, true);
  if (er !== r || ec !== c) select(er, ec, true, false);
  log.debug(`sheet ${sheets.find((x) => x.id === activeSheet)?.name ?? activeSheet} shown`);
  sheetsListeners.forEach((fn) => fn(sheets, activeSheet));
}

/** Replaces everything shown with a freshly loaded workbook. */
export function loadSheet(update) {
  sheetSelection.clear();
  activeSheet = null;
  setMarquee(null);
  applyUpdate({ ...update, full: true });
  grid.parentElement.focus();
}

/* ---------- setup ---------- */

export async function initTable(statusFn, editedFn = () => {}) {
  setStatus = statusFn;
  onEdited = editedFn;
  log = logger("table");
  grid = $("grid");
  rebuildAxes();
  renderWindow(true);
  const wrap = grid.parentElement;
  wrap.addEventListener("scroll", onScroll, { passive: true });
  new ResizeObserver(() => renderWindow()).observe(wrap);
  wrap.tabIndex = 0;
  editor = document.createElement("input");
  editor.className = "cell-editor";
  editor.setAttribute("aria-label", "Cell editor");
  wrap.append(editor);

  grid.addEventListener("mousedown", (e) => {
    const cell = e.target.closest("td");
    if (!cell || e.button !== 0 || !cellPos(cell)) return;
    if (editing && editing.from === "cell" && e.target === editor) return;
    // Picking cells for a dialog while a formula is being typed: the entry stays open
    if (editing && pickMode) {
      e.preventDefault();
      dragging = true;
      const p = cellPos(cell);
      if (p) select(p.r, p.c, e.shiftKey);
      return;
    }
    // No native text selection while dragging over cells (WebKitGTK paints it in blue over the grid).
    e.preventDefault();
    window.getSelection()?.removeAllRanges();
    if (editing) {
      // Confirm the open entry first, without moving: the click decides where the selection goes.
      // (Committing in the background let the late reply pull the selection back to the edited cell.)
      const pending = editing;
      commit(editing.from === "cell" ? editor.value : $("formula").value, null).then(() => {
        // Invalid entry: go back to the cell being edited, its editor stays open (as in the reference).
        if (editing === pending) {
          dragging = false;
          select(pending.r, pending.c);
          (pending.from === "cell" ? editor : $("formula")).focus();
        }
      });
    }
    // WebKitGTK does not always focus the grid when a non-selectable cell is clicked:
    // without focus, Shift+arrows and Canc would go nowhere.
    wrap.focus({ preventScroll: true });
    dragging = true;
    const p = cellPos(cell);
    select(p.r, p.c, e.shiftKey);
  });
  grid.addEventListener("mouseover", (e) => {
    const p = cellPos(e.target.closest("td"));
    if (dragging && p) select(p.r, p.c, true);
  });
  window.addEventListener("mouseup", () => {
    if (!dragging) return;
    dragging = false;
    $("name-box").value = addr(sel.r, sel.c);
    selectionEndListeners.forEach((fn) => fn(getRange()));
  });
  grid.addEventListener("dblclick", (e) => {
    if (cellPos(e.target.closest("td"))) startEdit(null);
  });
  wrap.addEventListener("keydown", onGridKey);
  editor.addEventListener("keydown", onEditorKey);
  editor.addEventListener("input", () => ($("formula").value = editor.value));

  const bar = $("formula");
  bar.addEventListener("focus", () => {
    if (!editing) startEdit(null, "bar");
  });
  bar.addEventListener("keydown", (e) => {
    if (!editing) startEdit(null, "bar");
    onEditorKey(e);
  });

  applyUpdate({ ...(await backend.tableCells()), full: true });
  select(0, 0);
  wrap.focus();
  log.info("table ready", { rows: ROWS, cols: COLS });
}
