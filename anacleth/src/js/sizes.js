// Anacleth Table: column widths and row heights (GRD-FMT-011), hide/unhide (GRD-FMT-012),
// and selecting whole rows and columns from the headers. Drag a header boundary to resize,
// double-click it to fit the content; Home › Cells › Format has the dialogs and commands.
import { structureButtons } from "./structure.js";
import { backend } from "./bridge.js";
import { ask } from "./dialog.js";
import { markEdited } from "./files.js";
import { closePop, popover } from "./format.js";
import { openFormatCells } from "./formatcells.js";
import { t } from "./i18n.js";
import { logger } from "./log.js";
import {
  applyUpdate, cellView, charsToWidth, COLS, colWidthPx, getActive, getDims, getRange, getZoom, isEditing, onDims,
  pxToPt, pxToWidth, rowDim, ROWS, selectRange, widthChars, cellsOfColumn, getDefaultFont, fontStack, mergeAt, rowHeightPx,
} from "./table.js";

const log = logger("sizes");
let setStatus = () => {};
const EDGE = 4; // pixels around a boundary that grab it
const grid = () => document.getElementById("grid");
const wrap = () => grid().parentElement;
const focusGrid = () => wrap().focus();

const fmtNum = (n) => (t("fmt.bold.letter") === "G" ? String(n).replace(".", ",") : String(n));
const parseNum = (s) => Number(String(s).trim().replace(",", "."));

/* ---------- applying ---------- */

async function size(what, g, value) {
  try {
    applyUpdate(await backend.tableSize(what, g, value));
    markEdited();
  } catch (e) {
    setStatus(t("size.error", { msg: String(e) }), true);
  }
  focusGrid();
}

export async function hide(cols, hidden, g = getRange()) {
  applyUpdate(await backend.tableHide(cols, hidden, g));
  markEdited();
  focusGrid();
}

/** The columns (or rows) a resize applies to: the whole selected columns when the dragged
 *  one is among them, as in the reference, otherwise just that one. */
function targets(cols, index) {
  const g = getRange();
  const whole = cols ? g.r1 === 0 && g.r2 === ROWS - 1 : g.c1 === 0 && g.c2 === COLS - 1;
  const [a, b] = cols ? [g.c1, g.c2] : [g.r1, g.r2];
  const range = whole && index >= a && index <= b ? [a, b] : [index, index];
  return cols ? { r1: 0, c1: range[0], r2: 0, c2: range[1] } : { r1: range[0], c1: 0, r2: range[1], c2: 0 };
}

/* ---------- fitting the content ---------- */

const canvas = document.createElement("canvas");

/** Pixels the widest content of column c needs (null when the column is empty). */
function contentWidth(c) {
  const ctx = canvas.getContext("2d");
  let max = null;
  const [defName, defSize] = getDefaultFont();
  for (const v of cellsOfColumn(c)) {
    if (!v.display || v.style?.wrap) continue;
    if (mergeAt(v.row, v.col)) continue; // AutoFit ignores merged cells
    const st = v.style ?? {};
    ctx.font = `${st.italic ? "italic " : ""}${st.bold ? "700 " : ""}${st.size ?? defSize}pt ${fontStack(st.font ?? defName)}`;
    const w = ctx.measureText(v.display).width + 6 + 2;
    max = Math.max(max ?? 0, Math.ceil(w));
  }
  return max;
}

async function autofitCols(g) {
  for (let c = g.c1; c <= g.c2; c++) {
    const px = contentWidth(c);
    if (px == null) continue; // an empty column keeps its width
    const w = Math.min(255, pxToWidth(Math.max(px, 12)));
    try {
      applyUpdate(await backend.tableSize("col", { r1: 0, c1: c, r2: 0, c2: c }, w));
    } catch (e) {
      log.warn(`autofit ${c}: ${e}`);
    }
  }
  markEdited();
  focusGrid();
}

/** Rows fit their content when they have no height of their own. */
const autofitRows = (g) => size("row", { r1: g.r1, c1: 0, r2: g.r2, c2: 0 }, null);

/* ---------- dialogs ---------- */

async function askNumber(title, label, value) {
  const { button, value: typed } = await ask({
    title,
    input: { value: fmtNum(value), label },
    buttons: [
      { id: "cancel", label: t("btn.cancel") },
      { id: "ok", label: t("btn.ok"), primary: true },
    ],
  });
  if (button !== "ok") return null;
  const n = parseNum(typed);
  if (!Number.isFinite(n) || n < 0) {
    setStatus(t("size.invalid"), true);
    return null;
  }
  return n;
}

export async function columnWidthDialog() {
  const g = getRange();
  const a = getActive();
  const current = widthChars(getDims().cols.find((x) => x[0] === a.col)?.[1] ?? getDims().defaultColWidth);
  const n = await askNumber(t("size.colwidth.title"), t("size.colwidth.label"), current);
  if (n == null) return focusGrid();
  if (n > 255) return setStatus(t("size.invalid"), true);
  await size("col", { r1: 0, c1: g.c1, r2: 0, c2: g.c2 }, charsToWidth(n));
}

export async function rowHeightDialog() {
  const g = getRange();
  const a = getActive();
  const d = rowDim(a.row);
  const current = d?.[1] ?? pxToPt(rowHeightPx(a.row));
  const n = await askNumber(t("size.rowheight.title"), t("size.rowheight.label"), current);
  if (n == null) return focusGrid();
  if (n > 409) return setStatus(t("size.invalid"), true);
  await size("row", { r1: g.r1, c1: 0, r2: g.r2, c2: 0 }, n);
}

async function defaultWidthDialog() {
  const n = await askNumber(t("size.defwidth.title"), t("size.colwidth.label"), widthChars(getDims().defaultColWidth));
  if (n == null) return focusGrid();
  if (n > 255) return setStatus(t("size.invalid"), true);
  await size("default_col", getRange(), charsToWidth(n));
}

/** Home › Cells › Format. */
export function cellsGroup() {
  const g = document.createElement("div");
  g.className = "group cells-group";
  const cmds = document.createElement("div");
  cmds.className = "cmds";
  const b = document.createElement("button");
  b.className = "cmd";
  b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="5" width="18" height="14" rx="1.5"/><path d="M3 10h18M10 5v14"/><path d="m15 13 2 2 2-2" /></svg><span>${t("size.format")}</span>`;
  b.title = t("size.format.tip");
  b.addEventListener("mousedown", (e) => e.preventDefault());
  b.addEventListener("click", () =>
    popover(b, (pop) => {
      pop.classList.add("border-pop");
      const item = (label, fn, key = "") => {
        const x = document.createElement("button");
        x.className = "menu-item";
        x.innerHTML = `<span>${label}</span>${key ? `<kbd>${key}</kbd>` : ""}`;
        x.addEventListener("click", () => {
          closePop();
          fn();
        });
        pop.append(x);
      };
      const head = (label) => pop.append(Object.assign(document.createElement("div"), { className: "pal-label", textContent: label }));
      item(t("fc.menu"), () => openFormatCells(), "Ctrl+1");
      head(t("size.section.size"));
      item(t("size.rowheight"), rowHeightDialog);
      item(t("size.autorow"), () => autofitRows(getRange()));
      item(t("size.colwidth"), columnWidthDialog);
      item(t("size.autocol"), () => autofitCols(getRange()));
      item(t("size.defwidth"), defaultWidthDialog);
      head(t("size.section.visibility"));
      item(t("size.hiderows"), () => hide(false, true), "Ctrl+9");
      item(t("size.hidecols"), () => hide(true, true), "Ctrl+0");
      item(t("size.unhiderows"), () => hide(false, false), "Ctrl+Shift+9");
      item(t("size.unhidecols"), () => hide(true, false), "Ctrl+Shift+0");
    }),
  );
  cmds.append(...structureButtons(), b);
  g.append(cmds);
  g.insertAdjacentHTML("beforeend", `<span class="label">${t("group.cells")}</span>`);
  return g;
}

/* ---------- headers: select, resize, fit ---------- */

/** Which boundary (if any) the pointer is on: {cols, index} of the column/row it resizes. */
function edgeAt(e) {
  const th = e.target.closest?.("th");
  if (!th || th.classList.contains("corner")) return null;
  const r = th.getBoundingClientRect();
  if (th.dataset.c != null) {
    const c = Number(th.dataset.c);
    if (e.clientX >= r.right - EDGE) return { cols: true, index: c, th };
    if (e.clientX <= r.left + EDGE && c > 0) return { cols: true, index: prevVisible(c, true), th };
  } else if (th.dataset.r != null) {
    const row = Number(th.dataset.r);
    if (e.clientY >= r.bottom - EDGE) return { cols: false, index: row, th };
    if (e.clientY <= r.top + EDGE && row > 0) return { cols: false, index: prevVisible(row, false), th };
  }
  return null;
}

function prevVisible(i, cols) {
  for (let j = i - 1; j >= 0; j--) {
    const hidden = cols ? colWidthPx(j) === 0 : rowDim(j)?.[2];
    if (!hidden) return j;
  }
  return i - 1;
}

let headerDrag = null; // {cols, anchor} while selecting whole rows/columns

function startResize(edge, e) {
  e.preventDefault();
  const w = wrap();
  const th = edge.cols ? grid().querySelector(`th[data-c="${edge.index}"]`) : grid().querySelector(`th[data-r="${edge.index}"]`);
  // Sizes in the sheet's own pixels; on screen they are scaled by the zoom
  const z = getZoom();
  const thRect = th.getBoundingClientRect();
  const start = Math.round((edge.cols ? thRect.width : thRect.height) / z);
  const origin = edge.cols ? e.clientX : e.clientY;
  const guide = document.createElement("div");
  guide.className = "size-guide";
  const tip = document.createElement("div");
  tip.className = "size-tip";
  document.body.append(tip);
  w.append(guide);
  const wr = w.getBoundingClientRect();
  const base = edge.cols ? thRect.left - wr.left + w.scrollLeft : thRect.top - wr.top + w.scrollTop;
  let px = start;
  const show = (ev) => {
    px = Math.max(0, Math.round(start + ((edge.cols ? ev.clientX : ev.clientY) - origin) / z));
    if (edge.cols) {
      Object.assign(guide.style, { left: `${base + px * z - 1}px`, top: `${w.scrollTop}px`, width: "2px", height: `${w.clientHeight}px` });
      tip.textContent = t("size.tip.width", { n: fmtNum(widthChars(pxToWidth(px))), px });
    } else {
      Object.assign(guide.style, { top: `${base + px * z - 1}px`, left: `${w.scrollLeft}px`, height: "2px", width: `${w.clientWidth}px` });
      tip.textContent = t("size.tip.height", { n: fmtNum(pxToPt(px)), px });
    }
    Object.assign(tip.style, { left: `${ev.clientX + 14}px`, top: `${ev.clientY + 14}px` });
  };
  show(e);
  const move = (ev) => show(ev);
  const up = async () => {
    window.removeEventListener("mousemove", move);
    window.removeEventListener("mouseup", up);
    guide.remove();
    tip.remove();
    if (px === start) return;
    const g = targets(edge.cols, edge.index);
    log.debug(`resize ${edge.cols ? "columns" : "rows"} to ${px}px`);
    await size(edge.cols ? "col" : "row", g, edge.cols ? (px === 0 ? 0 : pxToWidth(px)) : pxToPt(px));
  };
  window.addEventListener("mousemove", move);
  window.addEventListener("mouseup", up);
}

function selectHeaders(cols, a, b) {
  const [lo, hi] = [Math.min(a, b), Math.max(a, b)];
  if (cols) selectRange(0, lo, ROWS - 1, hi, false);
  else selectRange(lo, 0, hi, COLS - 1, false);
}

function onHeaderDown(e) {
  if (e.button !== 0 || isEditing()) return;
  const th = e.target.closest("th");
  if (!th) return;
  const edge = edgeAt(e);
  if (edge) return startResize(edge, e);
  e.preventDefault();
  focusGrid();
  if (th.classList.contains("corner")) return selectRange(0, 0, ROWS - 1, COLS - 1, false);
  const cols = th.dataset.c != null;
  const i = Number(cols ? th.dataset.c : th.dataset.r);
  const anchor = e.shiftKey ? (cols ? getActive().col : getActive().row) : i;
  selectHeaders(cols, anchor, i);
  headerDrag = { cols, anchor };
}

function onHeaderOver(e) {
  const th = e.target.closest?.("th");
  if (!th) return;
  if (headerDrag) {
    const i = headerDrag.cols ? th.dataset.c : th.dataset.r;
    if (i != null) selectHeaders(headerDrag.cols, headerDrag.anchor, Number(i));
  }
}

function onHeaderMove(e) {
  const th = e.target.closest?.("th");
  if (!th) return;
  const edge = edgeAt(e);
  th.classList.toggle("resize-col", Boolean(edge?.cols));
  th.classList.toggle("resize-row", Boolean(edge && !edge.cols));
}

function onHeaderDouble(e) {
  const edge = edgeAt(e);
  if (!edge) return;
  e.preventDefault();
  const g = targets(edge.cols, edge.index);
  if (edge.cols) autofitCols(g);
  else autofitRows(g);
}

/** Hidden columns and rows are marked in the headers by the grid itself (GRD-FMT-012). */
function markHidden() {}

/** Ctrl+9 / Ctrl+0 hide rows / columns, with Shift they show them again. */
function onShortcut(e) {
  if (!(e.ctrlKey || e.metaKey) || e.altKey || document.querySelector(".overlay")) return;
  const focus = document.activeElement;
  if (isEditing() || focus?.classList.contains("cell-editor") || focus?.id === "formula" || focus?.closest?.(".group")) return;
  const cols = { Digit9: false, Digit0: true }[e.code];
  if (cols === undefined) return;
  e.preventDefault();
  e.stopPropagation();
  hide(cols, !e.shiftKey);
}

export function initSizes(statusFn) {
  setStatus = statusFn;
  const g = grid();
  g.addEventListener("mousedown", (e) => {
    if (e.target.closest("th")) onHeaderDown(e);
  });
  g.addEventListener("mousemove", onHeaderMove);
  g.addEventListener("mouseover", onHeaderOver);
  g.addEventListener("dblclick", onHeaderDouble);
  window.addEventListener("mouseup", () => (headerDrag = null));
  document.addEventListener("keydown", onShortcut, true);
  onDims(markHidden);
  markHidden();
}
