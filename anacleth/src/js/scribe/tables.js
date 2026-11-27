// Anacleth Scribe: tables (stage 7f, PAG-TBL-001..012). The model is in schema.js (table >
// table_row > table_cell > blocks, as read by src-tauri/src/files/docx_tables.rs); this module
// draws tables as Word does and holds the commands of the Table Design and Table Layout tabs.
//
// Drawing: a node view gives each table its columns (the `grid` widths) and its place
// (indent, alignment); a plugin gives each cell its look, resolved like a word processor does:
// table style (with its conditional formats: header row, banded rows, first column…), then
// the table's own borders, then the cell's own borders and shading. What a table style says
// about paragraphs and text (spacing, bold header…) reaches the cell's paragraphs through CSS
// variables that the paragraph styles use as their fallbacks (styles.js), so a paragraph style
// still wins over the table style, as in Word.
//
// Editing uses prosemirror-tables (cell selection, row and column commands, merging).
import { Plugin, PluginKey, TextSelection, Selection } from "../../vendor/prosemirror-state/index.js";
import { Decoration, DecorationSet } from "../../vendor/prosemirror-view/index.js";
import { Fragment } from "../../vendor/prosemirror-model/index.js";
import { closeHistory } from "../../vendor/prosemirror-history/index.js";
import {
  CellSelection, TableMap, addColumn, addRow, cellAround, deleteColumn, deleteRow, deleteTable, goToNextCell, isInTable, mergeCells, selectedRect, splitCell,
  tableEditing,
} from "../../vendor/prosemirror-tables/index.js";
import { fontStack } from "../ui.js";
import { logger } from "../log.js";
import { lineCss, schema } from "./schema.js";
import { marksToProps } from "./styles.js";

const log = logger("scribe-table");
const TW = 15; // twips per CSS pixel

/* ---------- table styles ---------- */

const line = (sz, color = "auto", val = "single") => ({ val, sz, color, space: 0, x: null });
const allSides = (b) => ({ top: b, left: b, bottom: b, right: b, insideH: b, insideV: b });
const NONE = { val: "nil" };
const fill = (hex) => ({ fill: hex, raw: null });
const BOLD = { type: "bold" };
const color = (hex) => ({ type: "color", attrs: { hex } });

/** The product's own table designs: a plain grid and two looks in four colours. */
const PALETTES = {
  Blue: { dark: "2F5F8A", light: "DCE8F4", mid: "8FB3D6" },
  Green: { dark: "35704A", light: "DDEFE2", mid: "93C5A3" },
  Orange: { dark: "9C5418", light: "FBE6D2", mid: "E3AE7E" },
  Grey: { dark: "48484D", light: "ECECEE", mid: "B5B5BA" },
};
function banded(name, p) {
  return {
    id: `ScribeBanded${name}`, type: "table", name: `Scribe Banded ${name}`, basedOn: "TableNormal", priority: 50, primary: true, look: "banded",
    t: {
      tbl: { borders: { top: line(4, p.mid), left: line(4, p.mid), bottom: line(4, p.mid), right: line(4, p.mid), insideH: line(4, p.mid), insideV: NONE }, rowBand: 1, colBand: 1 },
      tc: {}, p: { after: 0, line: 240, lineRule: "auto" }, r: [],
      conds: {
        firstRow: { tbl: {}, tc: { shd: fill(p.dark), borders: { top: line(4, p.dark), left: line(4, p.dark), bottom: line(4, p.dark), right: line(4, p.dark), insideV: NONE } }, p: {}, r: [BOLD, color("FFFFFF")] },
        lastRow: { tbl: {}, tc: { borders: { top: line(6, p.dark, "double") } }, p: {}, r: [BOLD] },
        firstCol: { tbl: {}, tc: {}, p: {}, r: [BOLD] },
        lastCol: { tbl: {}, tc: {}, p: {}, r: [BOLD] },
        band1Vert: { tbl: {}, tc: { shd: fill(p.light) }, p: {}, r: [] },
        band1Horz: { tbl: {}, tc: { shd: fill(p.light) }, p: {}, r: [] },
      },
    },
  };
}
function lines(name, p) {
  return {
    id: `ScribeLines${name}`, type: "table", name: `Scribe Lines ${name}`, basedOn: "TableNormal", priority: 51, primary: true, look: "lines",
    t: {
      tbl: { borders: { top: line(8, p.dark), bottom: line(8, p.dark), insideH: line(4, p.mid), left: NONE, right: NONE, insideV: NONE }, rowBand: 1, colBand: 1 },
      tc: {}, p: { after: 0, line: 240, lineRule: "auto" }, r: [],
      conds: {
        firstRow: { tbl: {}, tc: { borders: { bottom: line(12, p.dark) } }, p: {}, r: [BOLD, color(p.dark)] },
        lastRow: { tbl: {}, tc: { borders: { top: line(8, p.dark) } }, p: {}, r: [BOLD] },
        firstCol: { tbl: {}, tc: {}, p: {}, r: [BOLD] },
        lastCol: { tbl: {}, tc: {}, p: {}, r: [BOLD] },
        band1Horz: { tbl: {}, tc: { shd: fill("F7F7F8") }, p: {}, r: [] },
      },
    },
  };
}
export const BUILTIN_TABLE = [
  {
    id: "TableNormal", type: "table", name: "Normal Table", default: true, semiHidden: true, unhide: true, priority: 99,
    t: { tbl: { indent: 0, mar: { top: 0, left: 108, bottom: 0, right: 108 } }, tc: {}, p: {}, r: [], conds: {} },
  },
  {
    id: "TableGrid", type: "table", name: "Table Grid", basedOn: "TableNormal", priority: 39, primary: true, look: "grid",
    t: { tbl: { borders: allSides(line(4)) }, tc: {}, p: { after: 0, line: 240, lineRule: "auto" }, r: [], conds: {} },
  },
  ...Object.entries(PALETTES).flatMap(([n, p]) => [banded(n, p), lines(n, p)]),
];

const norm = (s) => String(s ?? "").toLowerCase().replace(/\s+/g, "");
const tableStylesOf = (doc) => (doc.attrs.styles ?? []).filter((s) => s.type === "table" && !s.deleted);

/** The default table style's id (the one tables without a style use). */
export function defaultTableId(doc) {
  return tableStylesOf(doc).find((s) => s.default)?.id ?? "TableNormal";
}

/** A table style by id: the document's, else a built-in one (latent). */
export function tableStyleById(doc, id) {
  if (!id) return null;
  const list = tableStylesOf(doc);
  const own = list.find((s) => s.id === id);
  if (own) return own;
  const b = BUILTIN_TABLE.find((x) => x.id === id);
  return b && !list.some((s) => norm(s.name) === norm(b.name)) ? b : null;
}

/** The styles the gallery offers: the plain grid, the product's designs, then the file's own. */
export function galleryTableStyles(doc) {
  const own = tableStylesOf(doc);
  const builtins = BUILTIN_TABLE.filter((b) => b.primary).map((b) => own.find((s) => norm(s.name) === norm(b.name)) ?? { ...b, latent: true });
  const others = own.filter((s) => !s.default && !BUILTIN_TABLE.some((b) => norm(b.name) === norm(s.name)));
  return [...builtins, ...others];
}

/** Makes sure a style (from the gallery) is in the document: {id, styles | null}. */
export function ensureTableStyle(doc, ref) {
  if (!ref.latent) return { id: ref.id, styles: null };
  let list = [...(doc.attrs.styles ?? [])];
  const has = (b) => list.find((s) => s.type === "table" && !s.deleted && (norm(s.name) === norm(b.name) || s.id === b.id));
  const add = (b) => {
    const found = has(b);
    if (found) return found.id;
    let base = null;
    if (b.basedOn) {
      const parent = BUILTIN_TABLE.find((x) => x.id === b.basedOn);
      base = parent ? (parent.default && list.some((s) => s.type === "table" && s.default && !s.deleted) ? list.find((s) => s.type === "table" && s.default && !s.deleted).id : add(parent)) : b.basedOn;
    }
    let id = b.id;
    for (let i = 2; list.some((s) => s.id === id); i++) id = `${b.id}${i}`;
    const made = { ...b, id, basedOn: base, xml: null, custom: !b.default && b.id !== "TableGrid" };
    delete made.latent;
    delete made.look;
    if (made.default && list.some((s) => s.type === "table" && s.default && !s.deleted)) made.default = false;
    list.push(made);
    return id;
  };
  const id = add(ref);
  return { id, styles: list };
}

const mergeSides = (base, over) => (over ? { ...(base ?? {}), ...over } : base);
function mergePart(base, part) {
  if (!part) return base;
  return {
    tbl: { ...base.tbl, ...(part.tbl ?? {}), borders: mergeSides(base.tbl.borders, part.tbl?.borders), mar: mergeSides(base.tbl.mar, part.tbl?.mar) },
    tc: { ...base.tc, ...(part.tc ?? {}), borders: mergeSides(base.tc.borders, part.tc?.borders), mar: mergeSides(base.tc.mar, part.tc?.mar) },
    p: { ...base.p, ...Object.fromEntries(Object.entries(part.p ?? {}).filter(([, v]) => v !== null && v !== undefined)) },
    r: [...base.r, ...(part.r ?? [])],
  };
}
const EMPTY_PART = { tbl: {}, tc: {}, p: {}, r: [] };

const resolvedCache = new WeakMap(); // styles list → Map(id → resolved)
/** A table style through its "based on" chain: {tbl, tc, p, r, conds}. */
export function resolveTableStyle(doc, id) {
  const holder = doc.attrs.styles ?? BUILTIN_TABLE;
  let m = resolvedCache.get(holder);
  if (!m) resolvedCache.set(holder, (m = new Map()));
  const sid = id ?? defaultTableId(doc);
  if (m.has(sid)) return m.get(sid);
  const chain = [];
  const seen = new Set();
  for (let st = tableStyleById(doc, sid); st && !seen.has(st.id) && chain.length < 20; st = tableStyleById(doc, st.basedOn)) {
    seen.add(st.id);
    chain.unshift(st);
  }
  if (!chain.length && sid !== defaultTableId(doc)) return resolveTableStyle(doc, defaultTableId(doc));
  // A style without "based on" still starts from the normal table's cell margins
  let out = { ...EMPTY_PART, tbl: { mar: { top: 0, left: 108, bottom: 0, right: 108 } }, conds: {} };
  for (const st of chain) {
    const t = st.t ?? {};
    out = { ...mergePart(out, t), conds: out.conds };
    for (const [k, part] of Object.entries(t.conds ?? {})) out.conds[k] = mergePart(out.conds[k] ?? EMPTY_PART, part);
  }
  m.set(sid, out);
  return out;
}

/* ---------- the look of each cell ---------- */

/** Word's default look when a table says nothing: header row, first column, banded rows. */
export const DEFAULT_LOOK = { firstRow: true, lastRow: false, firstColumn: true, lastColumn: false, noHBand: false, noVBand: true };
export const lookOf = (table) => ({ ...DEFAULT_LOOK, ...(table.attrs.look ?? {}) });

/** CSS of one border line ("none" for nil/none). */
export function borderCss(b) {
  if (!b || !b.val || b.val === "nil" || b.val === "none") return "none";
  const pt = Math.max(0.25, (b.sz ?? 4) / 8);
  const c = !b.color || b.color === "auto" ? "#000" : `#${b.color}`;
  const v = b.val;
  if (v === "double" || v.startsWith("triple") || v.startsWith("thinThick") || v.startsWith("thickThin")) return `max(3px, ${(pt * 3).toFixed(2)}pt) double ${c}`;
  const style = v === "dotted" ? "dotted" : /dash/i.test(v) ? "dashed" : v === "inset" ? "inset" : v === "outset" ? "outset" : "solid";
  return `${pt.toFixed(2)}pt ${style} ${c}`;
}

/** Conditional formats that apply to a cell, in the order they are applied. */
function condsFor(look, rows, cols, r, c, rs, cs, rowBand, colBand) {
  const out = ["wholeTable"];
  const firstRow = look.firstRow && r === 0;
  const lastRow = look.lastRow && r + rs === rows && rows > 1;
  const firstCol = look.firstColumn && c === 0;
  const lastCol = look.lastColumn && c + cs === cols && cols > 1;
  if (!look.noVBand && !firstCol && !lastCol) {
    const i = c - (look.firstColumn ? 1 : 0);
    out.push(Math.floor(i / Math.max(1, colBand)) % 2 === 0 ? "band1Vert" : "band2Vert");
  }
  if (!look.noHBand && !firstRow && !lastRow) {
    const i = r - (look.firstRow ? 1 : 0);
    out.push(Math.floor(i / Math.max(1, rowBand)) % 2 === 0 ? "band1Horz" : "band2Horz");
  }
  if (firstCol) out.push("firstCol");
  if (lastCol) out.push("lastCol");
  if (firstRow) out.push("firstRow");
  if (lastRow) out.push("lastRow");
  if (firstRow && firstCol) out.push("nwCell");
  if (firstRow && lastCol) out.push("neCell");
  if (lastRow && firstCol) out.push("swCell");
  if (lastRow && lastCol) out.push("seCell");
  return out;
}

/** Borders of a region (table or conditional part) seen from one cell on its edges. */
function edges(b, atTop, atBottom, atLeft, atRight) {
  if (!b) return {};
  const out = {};
  const pick = (outer, inner, at) => (at ? b[outer] : b[inner]);
  const top = pick("top", "insideH", atTop);
  const bottom = pick("bottom", "insideH", atBottom);
  const left = pick("left", "insideV", atLeft);
  const right = pick("right", "insideV", atRight);
  if (top) out.top = top;
  if (bottom) out.bottom = bottom;
  if (left) out.left = left;
  if (right) out.right = right;
  return out;
}

/** The resolved look of a table's cells: Map(cell offset in the table → {style, cls}). */
const lookCache = new WeakMap(); // table node → {styles, compat, map}
export function tableLook(doc, table) {
  const hit = lookCache.get(table);
  if (hit && hit.styles === doc.attrs.styles && hit.compat === doc.attrs.compat) return hit;
  const st = resolveTableStyle(doc, table.attrs.style);
  const look = lookOf(table);
  const map = TableMap.get(table);
  const rows = map.height;
  const cols = map.width;
  const ta = table.attrs;
  const tblBorders = mergeSides(st.tbl.borders, ta.borders);
  const tblMar = { top: 0, left: 108, bottom: 0, right: 108, ...(st.tbl.mar ?? {}), ...(ta.mar ?? {}) };
  const cells = new Map();
  const seen = new Set();
  for (let i = 0; i < map.map.length; i++) {
    const off = map.map[i];
    if (seen.has(off)) continue;
    seen.add(off);
    const cell = table.nodeAt(off);
    const rect = map.findCell(off);
    const r = rect.top, c = rect.left, rs = rect.bottom - rect.top, cs = rect.right - rect.left;
    const atTop = r === 0, atBottom = r + rs === rows, atLeft = c === 0, atRight = c + cs === cols;
    let borders = edges(tblBorders, atTop, atBottom, atLeft, atRight);
    let shd = st.tc.shd?.fill ?? null;
    let valign = st.tc.valign ?? null;
    let mar = { ...tblMar, ...(st.tc.mar ?? {}) };
    const p = { ...st.p };
    let r0 = [...st.r];
    for (const k of condsFor(look, rows, cols, r, c, rs, cs, st.tbl.rowBand ?? 1, st.tbl.colBand ?? 1)) {
      const part = st.conds[k];
      if (!part) continue;
      // Rows' conditions see the row as their region; columns' the column; the rest the table
      const rowish = /Row|Horz/.test(k);
      const colish = /Col|Vert/.test(k);
      const cb = part.tc.borders;
      if (cb) {
        const e = rowish
          ? edges(cb, true, true, atLeft, atRight)
          : colish
            ? edges(cb, atTop, atBottom, true, true)
            : k.endsWith("Cell")
              ? edges(cb, true, true, true, true)
              : edges(cb, atTop, atBottom, atLeft, atRight);
        borders = { ...borders, ...e };
      }
      if (part.tbl.borders) borders = { ...borders, ...edges(part.tbl.borders, atTop, atBottom, atLeft, atRight) };
      if (part.tc.shd) shd = part.tc.shd.fill ?? shd;
      if (part.tc.valign) valign = part.tc.valign;
      if (part.tc.mar) mar = { ...mar, ...part.tc.mar };
      Object.assign(p, part.p);
      r0 = [...r0, ...part.r];
    }
    const ca = cell.attrs;
    if (ca.borders) borders = { ...borders, ...ca.borders };
    if (ca.shd) shd = ca.shd.fill ?? null;
    if (ca.valign) valign = ca.valign;
    if (ca.mar) mar = { ...mar, ...ca.mar };
    const rp = marksToProps(r0, {}, doc);
    const css = [
      `padding:${mar.top / TW}px ${mar.right / TW}px ${mar.bottom / TW}px ${mar.left / TW}px`,
      `border-top:${borderCss(borders.top)}`,
      `border-bottom:${borderCss(borders.bottom)}`,
      `border-left:${borderCss(borders.left)}`,
      `border-right:${borderCss(borders.right)}`,
      `vertical-align:${valign === "center" ? "middle" : valign === "bottom" ? "bottom" : "top"}`,
    ];
    if (shd && shd !== "auto") css.push(`background-color:#${shd}`);
    if (ca.noWrap) css.push("white-space:nowrap");
    // What the table style says about paragraphs and text (fallbacks of the paragraph styles)
    if (p.after !== undefined) css.push(`--tbl-after:${p.after / 20}pt`);
    if (p.before !== undefined) css.push(`--tbl-before:${p.before / 20}pt`);
    if (p.line) css.push(`--tbl-line:${lineCss(p.line, p.lineRule ?? "auto")}`);
    if (p.align) css.push(`--tbl-align:${p.align}`);
    if ("bold" in rp) css.push(`--tbl-b:${rp.bold ? 700 : 400}`);
    if ("italic" in rp) css.push(`--tbl-i:${rp.italic ? "italic" : "normal"}`);
    if (rp.size) css.push(`--tbl-size:${rp.size}pt`);
    if (rp.font) css.push(`--tbl-font:${fontStack(rp.font)}`);
    if (rp.color) css.push(`color:#${rp.color}`);
    const bordered = ["top", "bottom", "left", "right"].some((s) => borderCss(borders[s]) !== "none");
    cells.set(off, { style: css.join(";"), cls: bordered ? "" : "pm-noborder", r, c, rs, cs });
  }
  const out = { styles: doc.attrs.styles, compat: doc.attrs.compat, map, cells, mar: tblMar, indent: ta.indent ?? st.tbl.indent ?? 0 };
  lookCache.set(table, out);
  return out;
}

/** Cell decorations for every table of a document (nested ones too). */
function cellDecorations(doc) {
  const decos = [];
  doc.descendants((node, pos) => {
    if (node.isTextblock) return false;
    if (node.type !== schema.nodes.table) return true;
    const look = tableLook(doc, node);
    for (const [off, l] of look.cells) {
      const at = pos + 1 + off;
      const cell = node.nodeAt(off);
      decos.push(Decoration.node(at, at + cell.nodeSize, { style: l.style, class: l.cls || undefined }));
    }
    return true;
  });
  return DecorationSet.create(doc, decos);
}

/** Tables drawn outside an editor (headers and footers on the sheets): columns, place and the
 *  cells' look, as the node view and the plugin give them in the editor. */
export function styleStaticTables(doc, fragment, container) {
  const nodes = [];
  fragment.descendants((n) => {
    if (n.type === schema.nodes.table) nodes.push(n);
    return !n.isTextblock;
  });
  const doms = [...container.querySelectorAll("table")];
  nodes.forEach((node, i) => {
    const t = doms[i];
    if (!t) return;
    const look = tableLook(doc, node);
    const width = (node.attrs.grid ?? []).reduce((s, w) => s + w, 0);
    Object.assign(t.style, { width: `${width / TW}px`, tableLayout: "fixed", borderCollapse: "collapse" });
    if (node.attrs.align === "center") Object.assign(t.style, { marginLeft: "auto", marginRight: "auto" });
    else if (node.attrs.align === "right") t.style.marginLeft = "auto";
    else t.style.marginLeft = `${look.indent / TW}px`;
    const offs = [...look.cells.keys()].sort((a, b) => a - b);
    [...t.querySelectorAll(":scope > tbody > tr > td")].forEach((td, k) => {
      const l = look.cells.get(offs[k]);
      if (l) td.setAttribute("style", l.style);
    });
  });
}

/* ---------- the table's node view: columns and placement ---------- */

let gridlines = true; // View Gridlines: dashed lines where cells have no border

export class TableView {
  constructor(node, view) {
    this.node = node;
    this.view = view;
    this.dom = document.createElement("table");
    this.dom.className = "pm-table";
    this.colgroup = document.createElement("colgroup");
    this.contentDOM = document.createElement("tbody");
    this.dom.append(this.colgroup, this.contentDOM);
    this.render();
  }
  render() {
    const a = this.node.attrs;
    const grid = a.grid ?? [];
    const width = grid.reduce((s, w) => s + w, 0);
    const want = grid.map((w) => `${w / TW}px`).join(",");
    if (this.colgroup.dataset.w !== want) {
      this.colgroup.replaceChildren(
        ...grid.map((w) => {
          const c = document.createElement("col");
          c.style.width = `${w / TW}px`;
          return c;
        }),
      );
      this.colgroup.dataset.w = want;
    }
    const doc = this.view.state.doc;
    const look = tableLook(doc, this.node);
    // Older files (Word 2010 and before) measure the indent to the text of the first cell
    const shift = (doc.attrs.compat ?? 15) < 15 ? -(look.mar.left ?? 108) : 0;
    const s = this.dom.style;
    s.width = `${width / TW}px`;
    if (a.align === "center") Object.assign(s, { marginLeft: "auto", marginRight: "auto" });
    else if (a.align === "right") Object.assign(s, { marginLeft: "auto", marginRight: "0px" });
    else Object.assign(s, { marginLeft: `${(look.indent + shift) / TW}px`, marginRight: "0px" });
    s.backgroundColor = a.shd?.fill && a.shd.fill !== "auto" ? `#${a.shd.fill}` : "";
    this.dom.classList.toggle("pm-gridlines", gridlines);
  }
  update(node) {
    if (node.type !== this.node.type) return false;
    this.node = node;
    this.render();
    return true;
  }
  ignoreMutation(m) {
    return m.type === "attributes" && (m.target === this.dom || this.colgroup.contains(m.target));
  }
}

/* ---------- keeping tables whole ---------- */

/** Text width (twips) where a new table goes: the cell's, or the section's text area. */
export function textWidthAt(state, sectWidth) {
  const $from = state.selection.$from;
  for (let d = $from.depth; d > 0; d--) {
    const n = $from.node(d);
    if (n.type === schema.nodes.table_cell) {
      const table = $from.node(d - 2);
      const map = TableMap.get(table);
      const rect = map.findCell($from.before(d) - $from.start(d - 2));
      const w = (table.attrs.grid ?? []).slice(rect.left, rect.right).reduce((s, x) => s + x, 0);
      const look = tableLook(state.doc, table);
      return Math.max(720, w - (look.mar.left ?? 108) - (look.mar.right ?? 108));
    }
  }
  return sectWidth;
}

/** Width (twips) the table at the selection can take: its cell's (nested table) or the text area. */
export function tableSpaceAt(state, sectWidth) {
  const at = tableAt(state);
  if (!at) return sectWidth;
  const $t = state.doc.resolve(at.pos);
  for (let d = $t.depth; d > 0; d--) {
    if ($t.node(d).type !== schema.nodes.table_cell) continue;
    const table = $t.node(d - 2);
    const map = TableMap.get(table);
    const rect = map.findCell($t.before(d) - $t.start(d - 2));
    const w = (table.attrs.grid ?? []).slice(rect.left, rect.right).reduce((s, x) => s + x, 0);
    const look = tableLook(state.doc, table);
    return Math.max(720, w - (look.mar.left ?? 108) - (look.mar.right ?? 108));
  }
  return sectWidth;
}

/** Grids that match their tables, and a paragraph after a table that ends the document or a cell. */
function fixups(state) {
  const tr = state.tr;
  const walk = (node, pos) => {
    node.forEach((child, off) => {
      const at = pos + off;
      if (child.type === schema.nodes.table) {
        const map = TableMap.get(child);
        const grid = child.attrs.grid ?? [];
        if (grid.length !== map.width) {
          const avg = grid.length ? Math.round(grid.reduce((s, w) => s + w, 0) / grid.length) : 1800;
          const next = Array.from({ length: map.width }, (_, i) => grid[i] ?? avg);
          tr.setNodeMarkup(tr.mapping.map(at), null, { ...child.attrs, grid: next });
        }
      }
      if (!child.isTextblock && !child.isAtom) walk(child, at + 1);
    });
    const last = node.lastChild;
    if (last?.type === schema.nodes.table && (node.type === schema.nodes.doc || node.type === schema.nodes.table_cell)) {
      tr.insert(tr.mapping.map(pos + node.content.size), schema.nodes.paragraph.create());
    }
  };
  walk(state.doc, 0);
  return tr.docChanged ? tr.setMeta("addToHistory", false) : null;
}

/* ---------- the plugin ---------- */

const key = new PluginKey("tables");

/** Column and row borders that can be dragged (PAG-TBL-004). */
function edgeAt(view, e) {
  const td = e.target.closest?.("td");
  if (!td || !view.dom.contains(td)) return null;
  const r = td.getBoundingClientRect();
  const near = 4;
  let pos;
  try {
    pos = view.posAtDOM(td, 0);
  } catch {
    return null;
  }
  const $pos = view.state.doc.resolve(pos);
  let d = $pos.depth;
  while (d > 0 && $pos.node(d).type !== schema.nodes.table_cell) d--;
  if (d < 2) return null;
  const table = $pos.node(d - 2);
  const tableStart = $pos.start(d - 2);
  const map = TableMap.get(table);
  const rect = map.findCell($pos.before(d) - tableStart);
  if (Math.abs(e.clientX - r.right) <= near) return { kind: "col", b: rect.right - 1, table, tablePos: tableStart - 1, td };
  if (Math.abs(e.clientX - r.left) <= near && rect.left > 0) return { kind: "col", b: rect.left - 1, table, tablePos: tableStart - 1, td };
  if (Math.abs(e.clientY - r.bottom) <= near) return { kind: "row", row: rect.bottom - 1, table, tablePos: tableStart - 1, td };
  return null;
}

function startDrag(view, e, edge) {
  e.preventDefault();
  const scale = view.dom.getBoundingClientRect().width / (view.dom.offsetWidth || 1) || 1;
  const guide = document.createElement("div");
  guide.className = `pm-drag-guide ${edge.kind}`;
  const tr = edge.td.closest("table").getBoundingClientRect();
  if (edge.kind === "col") Object.assign(guide.style, { left: `${e.clientX}px`, top: `${tr.top}px`, height: `${tr.height}px` });
  else Object.assign(guide.style, { top: `${e.clientY}px`, left: `${tr.left}px`, width: `${tr.width}px` });
  document.body.append(guide);
  const x0 = e.clientX, y0 = e.clientY;
  const move = (ev) => {
    if (edge.kind === "col") guide.style.left = `${ev.clientX}px`;
    else guide.style.top = `${ev.clientY}px`;
  };
  const up = (ev) => {
    document.removeEventListener("mousemove", move, true);
    document.removeEventListener("mouseup", up, true);
    guide.remove();
    const table = view.state.doc.nodeAt(edge.tablePos);
    if (!table || table.type !== schema.nodes.table) return;
    if (edge.kind === "col") {
      const d = Math.round(((ev.clientX - x0) / scale) * TW);
      if (Math.abs(d) < 15) return;
      const grid = [...table.attrs.grid];
      const b = edge.b;
      const MIN = 280;
      let dd = Math.max(MIN - grid[b], d);
      if (b + 1 < grid.length) dd = Math.min(dd, grid[b + 1] - MIN);
      grid[b] += dd;
      if (b + 1 < grid.length) grid[b + 1] -= dd;
      const attrs = { ...table.attrs, grid };
      if (attrs.width?.type === "dxa") attrs.width = { w: grid.reduce((s, w) => s + w, 0), type: "dxa" };
      view.dispatch(closeHistory(view.state.tr.setNodeMarkup(edge.tablePos, null, attrs)));
      log.debug(`column ${b + 1} width ${grid[b]} twips (dragged)`);
    } else {
      const map = TableMap.get(table);
      const rowPos = edge.tablePos + 1 + rowOffset(table, edge.row);
      const row = table.child(edge.row);
      const tdEl = edge.td.closest("tr");
      const h0 = tdEl.getBoundingClientRect().height / scale;
      const h = Math.max(6, h0 + (ev.clientY - y0) / scale);
      if (Math.abs(ev.clientY - y0) < 2) return;
      view.dispatch(closeHistory(view.state.tr.setNodeMarkup(rowPos, null, { ...row.attrs, height: Math.round(h * TW), hRule: row.attrs.hRule === "exact" ? "exact" : "atLeast" })));
      log.debug(`row ${edge.row + 1} height ${Math.round(h * TW)} twips (dragged; ${map.width} columns)`);
    }
    view.focus();
  };
  document.addEventListener("mousemove", move, true);
  document.addEventListener("mouseup", up, true);
}

const rowOffset = (table, i) => {
  let off = 0;
  for (let k = 0; k < i; k++) off += table.child(k).nodeSize;
  return off;
};

export function tablesPlugin() {
  return new Plugin({
    key,
    state: {
      init: (_c, state) => cellDecorations(state.doc),
      apply: (tr, set, _old, state) => (tr.docChanged || tr.getMeta(key) ? cellDecorations(state.doc) : set),
    },
    props: {
      decorations: (state) => key.getState(state),
      nodeViews: { table: (node, view) => new TableView(node, view) },
      handleDOMEvents: {
        mousemove(view, e) {
          if (e.buttons) return false;
          const edge = edgeAt(view, e);
          view.dom.classList.toggle("pm-col-resize", edge?.kind === "col");
          view.dom.classList.toggle("pm-row-resize", edge?.kind === "row");
          return false;
        },
        mousedown(view, e) {
          if (e.button !== 0) return false;
          const edge = edgeAt(view, e);
          if (!edge) return false;
          startDrag(view, e, edge);
          return true;
        },
      },
    },
    appendTransaction: (trs, _old, state) => (trs.some((t) => t.docChanged) ? fixups(state) : null),
  });
}

/** Plugins a ProseMirror state needs for tables (the text, headers and footers). */
export function tablePlugins() {
  // Ours first: dragging a border must not start a cell selection
  return [tablesPlugin(), tableEditing()];
}

/** View Gridlines on or off (PAG-TBL: dashed lines for cells without borders). */
export function setGridlines(on, view) {
  gridlines = on;
  document.querySelectorAll(".scribe-text table.pm-table").forEach((t) => t.classList.toggle("pm-gridlines", on));
  view?.dispatch(view.state.tr.setMeta(key, true).setMeta("addToHistory", false));
}
export const gridlinesShown = () => gridlines;

/* ---------- where the selection is ---------- */

/** The table around the selection: {node, pos, start, map, rect (selected cells), cell} or null. */
export function tableAt(state) {
  if (!isInTable(state)) return null;
  try {
    const rect = selectedRect(state);
    const pos = rect.tableStart - 1;
    const $cell = cellAround(state.selection.$head) ?? cellAround(state.selection.$anchor);
    return { node: rect.table, pos, start: rect.tableStart, map: rect.map, rect, cellPos: $cell ? $cell.pos : null };
  } catch {
    return null;
  }
}

/** Cells of the selection (positions and nodes). */
export function selectedCells(state) {
  const at = tableAt(state);
  if (!at) return [];
  const out = [];
  const seen = new Set();
  const { map, rect, start, node } = at;
  for (let r = rect.top; r < rect.bottom; r++)
    for (let c = rect.left; c < rect.right; c++) {
      const off = map.map[r * map.width + c];
      if (seen.has(off)) continue;
      seen.add(off);
      out.push({ pos: start + off, node: node.nodeAt(off), rect: map.findCell(off) });
    }
  return out;
}

/* ---------- commands ---------- */

let viewOf = () => null;
/** The editor the commands act on (doc.js's getView). */
export const setTableView = (fn) => (viewOf = fn);

function run(tr, label) {
  const view = viewOf();
  view.dispatch(closeHistory(tr).scrollIntoView());
  view.focus();
  log.debug(label);
  return true;
}

/** A prosemirror-tables command on the active editor, as one undo step. */
function pmCommand(cmd, label, after = null) {
  const view = viewOf();
  let done = false;
  cmd(view.state, (tr) => {
    if (after) after(tr);
    view.dispatch(closeHistory(tr).scrollIntoView());
    done = true;
  });
  if (done) log.debug(label);
  view.focus();
  return done;
}

/** An empty cell (one paragraph) with the given attributes. */
const emptyCell = (attrs = null) => schema.nodes.table_cell.create(attrs, schema.nodes.paragraph.create());

/**
 * Inserts a table of `rows` × `cols` at the cursor (PAG-TBL-001): between paragraphs, or
 * splitting the paragraph. `opts`: {width (twips of text), grid, style, autofit: "fixed" | "contents" | "window"}.
 */
export function insertTable(rows, cols, opts = {}) {
  const view = viewOf();
  const state = view.state;
  rows = Math.max(1, Math.min(500, rows));
  cols = Math.max(1, Math.min(63, cols));
  const tr = state.tr;
  let styleId = opts.style ?? null;
  if (opts.styleRef) {
    const e = ensureTableStyle(tr.doc, opts.styleRef);
    if (e.styles) tr.setDocAttribute("styles", e.styles);
    styleId = e.id;
  }
  const total = opts.width;
  const colW = opts.colWidth ?? Math.floor(total / cols);
  const grid = Array.from({ length: cols }, () => colW);
  const attrs = {
    style: styleId,
    grid,
    look: { ...DEFAULT_LOOK },
    width: opts.autofit === "window" ? { w: 5000, type: "pct" } : opts.autofit === "fixed" && opts.colWidth ? { w: colW * cols, type: "dxa" } : null,
    layout: opts.autofit === "fixed" && opts.colWidth ? "fixed" : null,
  };
  const table = schema.nodes.table.create(attrs, Array.from({ length: rows }, () => schema.nodes.table_row.create(null, Array.from({ length: cols }, () => emptyCell()))));
  if (!tr.selection.empty) tr.deleteSelection();
  const $from = tr.selection.$from;
  const para = $from.parent;
  let at;
  if (!para.isTextblock) at = $from.pos;
  else if ($from.parentOffset === 0) at = $from.before();
  else if ($from.parentOffset === para.content.size) at = $from.after();
  else {
    tr.split($from.pos);
    at = tr.mapping.map($from.pos) - 1;
  }
  tr.insert(at, table);
  tr.setSelection(TextSelection.near(tr.doc.resolve(at + 4)));
  return run(tr, `table inserted (${rows}×${cols})`);
}

/** Columns' widths after inserting `n` columns at `index` (the new ones as wide as `like`). */
function widerGrid(grid, index, n, like, textWidth) {
  const out = [...grid];
  out.splice(index, 0, ...Array(n).fill(like));
  const sum = out.reduce((s, w) => s + w, 0);
  const before = grid.reduce((s, w) => s + w, 0);
  // A table that fitted the text area still does: every column gives some room
  if (textWidth && before <= textWidth + 15 && sum > textWidth) return out.map((w) => Math.max(200, Math.round((w * textWidth) / sum)));
  return out;
}

/** Insert Above / Below (rows) or Left / Right (columns) (PAG-TBL-003). */
export function insertRowsCols(where, textWidth = null) {
  const view = viewOf();
  const at = tableAt(view.state);
  if (!at) return false;
  const { rect } = at;
  const tr = view.state.tr;
  if (where === "above" || where === "below") {
    const n = rect.bottom - rect.top;
    for (let i = 0; i < n; i++) {
      const r = selectedRect(view.state.apply(tr));
      addRow(tr, r, where === "above" ? rect.top : rect.bottom + i);
    }
    // New rows below a header row are not header rows
    const table = tr.doc.nodeAt(at.pos);
    if (where === "above" && rect.top === 0) {
      table.forEach((row, off, i) => {
        if (i < n && row.attrs.header) tr.setNodeMarkup(at.pos + 1 + off, null, { ...row.attrs, header: null });
      });
    }
    return run(tr, `${n} row(s) inserted ${where}`);
  }
  const n = rect.right - rect.left;
  const col = where === "left" ? rect.left : rect.right;
  for (let i = 0; i < n; i++) {
    const r = selectedRect(view.state.apply(tr));
    addColumn(tr, r, col + (where === "left" ? 0 : i));
  }
  const table = tr.doc.nodeAt(at.pos);
  const like = at.node.attrs.grid[where === "left" ? rect.left : rect.right - 1] ?? 1800;
  tr.setNodeMarkup(at.pos, null, { ...table.attrs, grid: widerGrid(at.node.attrs.grid, col, n, like, textWidth) });
  return run(tr, `${n} column(s) inserted ${where}`);
}

/** Delete rows, columns, cells or the table (PAG-TBL-003). */
export function deleteRowsCols(what) {
  const view = viewOf();
  const at = tableAt(view.state);
  if (!at) return false;
  if (what === "table" || (what === "rows" && at.rect.top === 0 && at.rect.bottom === at.map.height) || (what === "cols" && at.rect.left === 0 && at.rect.right === at.map.width)) {
    return pmCommand(deleteTable, "table deleted");
  }
  if (what === "rows") return pmCommand(deleteRow, "row(s) deleted");
  if (what === "cols") {
    const { left, right } = at.rect;
    const grid = [...at.node.attrs.grid];
    grid.splice(left, right - left);
    return pmCommand(deleteColumn, "column(s) deleted", (tr) => {
      const t = tr.doc.nodeAt(at.pos);
      if (t?.type === schema.nodes.table) tr.setNodeMarkup(at.pos, null, { ...t.attrs, grid });
    });
  }
  return false;
}

/**
 * Delete Cells: shift the cells left (the row loses them) or up (the column below moves up), or
 * delete entire rows or columns (Word's dialog).
 */
export function deleteCells(how) {
  if (how === "rows") return deleteRowsCols("rows");
  if (how === "cols") return deleteRowsCols("cols");
  const view = viewOf();
  const at = tableAt(view.state);
  if (!at) return false;
  const { map, rect, node, start } = at;
  const tr = view.state.tr;
  if (how === "left") {
    // Each selected row loses the selected cells; it gets empty cells at its end
    for (let r = rect.top; r < rect.bottom; r++) {
      const offs = new Set();
      for (let c = rect.left; c < rect.right; c++) offs.add(map.map[r * map.width + c]);
      const rowOffs = [...offs].filter((o) => map.findCell(o).top === r);
      if (!rowOffs.length) continue;
      const rowStart = start + map.positionAt(r, 0, node);
      const $row = tr.doc.resolve(tr.mapping.map(rowStart));
      const rowEnd = $row.end();
      let width = 0;
      for (const o of rowOffs.sort((a, b) => b - a)) {
        const cell = node.nodeAt(o);
        width += cell.attrs.colspan;
        tr.delete(tr.mapping.map(start + o), tr.mapping.map(start + o + cell.nodeSize));
      }
      const mappedEnd = tr.mapping.map(rowEnd);
      tr.insert(mappedEnd, Array.from({ length: width }, () => emptyCell()));
    }
    return run(tr, "cells deleted (shift left)");
  }
  // Shift up: the content of the cells below moves up, the last rows get empty cells
  for (let c = rect.left; c < rect.right; c++) {
    const col = [];
    for (let r = 0; r < map.height; r++) {
      const o = map.map[r * map.width + c];
      if (col[col.length - 1]?.o !== o) col.push({ o, r });
    }
    const content = col.map((x) => node.nodeAt(x.o).content);
    const sel = col.map((x, i) => (x.r >= rect.top && x.r < rect.bottom ? i : -1)).filter((i) => i >= 0);
    const kept = content.filter((_, i) => !sel.includes(i));
    while (kept.length < content.length) kept.push(Fragment.from(schema.nodes.paragraph.create()));
    col.forEach((x, i) => {
      const cell = node.nodeAt(x.o);
      const from = tr.mapping.map(start + x.o + 1);
      const to = tr.mapping.map(start + x.o + cell.nodeSize - 1);
      tr.replaceWith(from, to, kept[i]);
    });
  }
  return run(tr, "cells deleted (shift up)");
}

export function mergeSelected() {
  return pmCommand(mergeCells, "cells merged");
}

/**
 * Split Cells into `cols` × `rows` (PAG-TBL-003). A merged cell first goes back to its parts;
 * an ordinary cell gets new grid columns (other rows' cells span them) and new rows (other
 * cells of its row span them).
 */
export function splitInto(cols, rows) {
  const view = viewOf();
  const at = tableAt(view.state);
  if (!at) return false;
  const cell = at.cellPos !== null ? view.state.doc.nodeAt(at.cellPos) : null;
  if (!cell) return false;
  if (cell.attrs.colspan > 1 || cell.attrs.rowspan > 1) {
    if (cols <= cell.attrs.colspan && rows <= cell.attrs.rowspan) return pmCommand(splitCell, "cell split");
  }
  cols = Math.max(1, Math.min(20, cols));
  rows = Math.max(1, Math.min(20, rows));
  if (cols === 1 && rows === 1) return false;
  const { node, map, start, pos } = at;
  const off = at.cellPos - start;
  const r0 = map.findCell(off);
  const tr = view.state.tr;
  const grid = [...node.attrs.grid];
  const a = cell.attrs;
  // Columns: the cell's last grid column is divided into `cols` parts
  if (cols > 1) {
    const c = r0.right - 1;
    const w = grid[c];
    const part = Math.max(200, Math.floor(w / cols));
    grid.splice(c, 1, ...Array(cols).fill(part));
    // Every other cell over column c spans the new columns too
    const seen = new Set();
    for (let r = 0; r < map.height; r++) {
      const o = map.map[r * map.width + c];
      if (seen.has(o) || o === off) continue;
      seen.add(o);
      const other = node.nodeAt(o);
      tr.setNodeMarkup(start + o, null, { ...other.attrs, colspan: other.attrs.colspan + cols - 1, colwidth: null });
    }
  }
  // The cell itself: its content in the first part, empty parts after it
  const first = schema.nodes.table_cell.create({ ...a, colspan: a.colspan, rowspan: a.rowspan, colwidth: null }, cell.content);
  const extra = Array.from({ length: cols - 1 }, () => emptyCell({ ...a, colspan: 1, rowspan: a.rowspan, colwidth: null }));
  const firstCells = [first, ...extra];
  tr.replaceWith(tr.mapping.map(at.cellPos), tr.mapping.map(at.cellPos + cell.nodeSize), firstCells);
  // Rows: the cell's row is repeated; cells of the row outside the split span the new rows
  if (rows > 1) {
    const t2 = tr.doc.nodeAt(pos);
    const m2 = TableMap.get(t2);
    const rowIdx = r0.top;
    const row = t2.child(rowIdx);
    const off2 = tr.mapping.map(at.cellPos) - (pos + 1);
    const rowStart = rowOffset(t2, rowIdx) + 1;
    const parts = new Set();
    row.forEach((c, o) => {
      const abs = rowStart + o;
      if (abs >= off2 && parts.size < cols) parts.add(abs);
    });
    const seen = new Set();
    for (let c = 0; c < m2.width; c++) {
      const o = m2.map[rowIdx * m2.width + c];
      if (seen.has(o) || parts.has(o)) continue;
      seen.add(o);
      const other = t2.nodeAt(o);
      tr.setNodeMarkup(pos + 1 + o, null, { ...other.attrs, rowspan: other.attrs.rowspan + rows - 1 });
    }
    const newCells = () => [emptyCell({ ...a, colspan: a.colspan, rowspan: 1, colwidth: null }), ...Array.from({ length: cols - 1 }, () => emptyCell({ ...a, colspan: 1, rowspan: 1, colwidth: null }))];
    const newRows = Array.from({ length: rows - 1 }, () => schema.nodes.table_row.create({ ...row.attrs, header: null }, newCells()));
    const rowEnd = pos + 1 + rowOffset(t2, rowIdx) + row.nodeSize;
    tr.insert(rowEnd, newRows);
  }
  const t3 = tr.doc.nodeAt(pos);
  tr.setNodeMarkup(pos, null, { ...t3.attrs, grid });
  return run(tr, `cell split into ${cols}×${rows}`);
}

/** Split Table: the rows from the cursor's on become a table of their own (PAG-TBL-003). */
export function splitTable() {
  const view = viewOf();
  const at = tableAt(view.state);
  if (!at) return false;
  const r = at.rect.top;
  if (r === 0) {
    // At the first row: a paragraph goes before the table
    const tr = view.state.tr.insert(at.pos, schema.nodes.paragraph.create());
    tr.setSelection(TextSelection.create(tr.doc, at.pos + 1));
    return run(tr, "paragraph before the table");
  }
  const table = at.node;
  const head = [];
  const tail = [];
  table.forEach((row, _o, i) => (i < r ? head : tail).push(row));
  // Cells spanning across the split are cut at it
  const map = at.map;
  const fixRows = (rowsList, offset) => rowsList.map((row, i) => {
    const cells = [];
    row.forEach((cell) => {
      const rr = offset + i;
      const off = map.map.findIndex((o) => table.nodeAt(o) === cell);
      const rect = off >= 0 ? map.findCell(map.map[off]) : { top: rr, bottom: rr + 1 };
      const limit = offset === 0 ? r : map.height;
      const rs = Math.min(rect.bottom, limit) - rr;
      cells.push(cell.attrs.rowspan !== rs ? cell.type.create({ ...cell.attrs, rowspan: Math.max(1, rs) }, cell.content) : cell);
    });
    return row.type.create(row.attrs, cells);
  });
  const first = table.type.create(table.attrs, fixRows(head, 0));
  const second = table.type.create(table.attrs, fixRows(tail, r));
  const tr = view.state.tr.replaceWith(at.pos, at.pos + table.nodeSize, [first, schema.nodes.paragraph.create(), second]);
  tr.setSelection(TextSelection.create(tr.doc, at.pos + first.nodeSize + 1));
  return run(tr, "table split");
}

/** Select › Cell / Column / Row / Table. */
export function selectPart(what) {
  const view = viewOf();
  const at = tableAt(view.state);
  if (!at) return false;
  const { start, map, rect } = at;
  const cellPos = (r, c) => start + map.map[r * map.width + c];
  let sel;
  if (what === "cell") sel = new CellSelection(view.state.doc.resolve(cellPos(rect.top, rect.left)));
  else if (what === "row") sel = CellSelection.rowSelection(view.state.doc.resolve(cellPos(rect.top, 0)), view.state.doc.resolve(cellPos(rect.bottom - 1, map.width - 1)));
  else if (what === "col") sel = CellSelection.colSelection(view.state.doc.resolve(cellPos(0, rect.left)), view.state.doc.resolve(cellPos(map.height - 1, rect.right - 1)));
  else sel = new CellSelection(view.state.doc.resolve(cellPos(0, 0)), view.state.doc.resolve(cellPos(map.height - 1, map.width - 1)));
  view.dispatch(view.state.tr.setSelection(sel));
  view.focus();
  return true;
}

/** Changes the attributes of the selected cells: `patch(attrs, cell)` returns those to change. */
export function setCells(patch, label) {
  const view = viewOf();
  const cells = selectedCells(view.state);
  if (!cells.length) return false;
  const tr = view.state.tr;
  for (const c of cells) tr.setNodeMarkup(c.pos, null, { ...c.node.attrs, ...patch(c.node.attrs, c) });
  return run(tr, label);
}

/** Changes the table's attributes: `patch(attrs, at)` returns those to change. */
export function setTable(patch, label, docAttrs = null) {
  const view = viewOf();
  const at = tableAt(view.state);
  if (!at) return false;
  const tr = view.state.tr;
  for (const [k, v] of Object.entries(docAttrs ?? {})) tr.setDocAttribute(k, v);
  tr.setNodeMarkup(at.pos, null, { ...at.node.attrs, ...patch(at.node.attrs, at) });
  return run(tr, label);
}

/** Changes the selected rows: `patch(attrs, index)`. */
export function setRows(patch, label) {
  const view = viewOf();
  const at = tableAt(view.state);
  if (!at) return false;
  const tr = view.state.tr;
  at.node.forEach((row, off, i) => {
    if (i >= at.rect.top && i < at.rect.bottom) tr.setNodeMarkup(at.pos + 1 + off, null, { ...row.attrs, ...patch(row.attrs, i) });
  });
  return run(tr, label);
}

/** Repeat as header row: the rows from the first one down to the selection's last (PAG-TBL-006). */
export function toggleHeaderRows() {
  const view = viewOf();
  const at = tableAt(view.state);
  if (!at) return false;
  const on = !at.node.child(at.rect.top).attrs.header;
  const tr = view.state.tr;
  at.node.forEach((row, off, i) => {
    const want = on ? i < at.rect.bottom || (row.attrs.header && i < at.rect.top) : i < at.rect.top && row.attrs.header;
    if (Boolean(row.attrs.header) !== Boolean(want)) tr.setNodeMarkup(at.pos + 1 + off, null, { ...row.attrs, header: want ? true : null });
  });
  return run(tr, `header rows ${on ? "on" : "off"}`);
}

/** Column width (twips) of the selected columns (PAG-TBL-004). */
export function setColumnWidth(tw) {
  return setTable((a, at) => {
    const grid = [...a.grid];
    for (let c = at.rect.left; c < at.rect.right; c++) grid[c] = Math.max(200, Math.round(tw));
    const out = { grid };
    if (a.width?.type === "dxa") out.width = { w: grid.reduce((s, w) => s + w, 0), type: "dxa" };
    return out;
  }, `column width ${tw}`);
}

/** Row height (twips, "atLeast" or "exact"; null = automatic). */
export function setRowHeight(tw, rule = "atLeast") {
  return setRows(() => ({ height: tw ? Math.round(tw) : null, hRule: tw ? rule : null }), `row height ${tw ?? "auto"}`);
}

/** Distribute Rows / Columns: the same height or width for the selection (PAG-TBL-004). */
export function distribute(what) {
  const view = viewOf();
  const at = tableAt(view.state);
  if (!at) return false;
  if (what === "cols") {
    return setTable((a) => {
      const grid = [...a.grid];
      const { left, right } = at.rect;
      const n = right - left === 1 ? grid.length : right - left;
      const from = right - left === 1 ? 0 : left;
      const total = grid.slice(from, from + n).reduce((s, w) => s + w, 0);
      for (let c = from; c < from + n; c++) grid[c] = Math.round(total / n);
      return { grid };
    }, "columns distributed");
  }
  // Rows: the average of their current heights, as a minimum
  const dom = view.nodeDOM(at.pos);
  const trs = dom ? [...dom.querySelectorAll(":scope > tbody > tr")] : [];
  const scale = view.dom.getBoundingClientRect().width / (view.dom.offsetWidth || 1) || 1;
  const { top, bottom } = at.rect.bottom - at.rect.top === 1 ? { top: 0, bottom: at.map.height } : at.rect;
  const hs = trs.slice(top, bottom).map((x) => x.getBoundingClientRect().height / scale);
  if (!hs.length) return false;
  const avg = Math.round((hs.reduce((s, h) => s + h, 0) / hs.length) * TW);
  const tr = view.state.tr;
  at.node.forEach((row, off, i) => {
    if (i >= top && i < bottom) tr.setNodeMarkup(at.pos + 1 + off, null, { ...row.attrs, height: avg, hRule: "atLeast" });
  });
  return run(tr, "rows distributed");
}

/**
 * AutoFit (PAG-TBL-005): "contents" measures what the cells need, "window" fills the text
 * width, "fixed" keeps the current widths.
 */
export function autoFit(kind, textWidth) {
  const view = viewOf();
  const at = tableAt(view.state);
  if (!at) return false;
  const grid = [...at.node.attrs.grid];
  const sum = grid.reduce((s, w) => s + w, 0);
  if (kind === "fixed") return setTable(() => ({ layout: "fixed", width: { w: sum, type: "dxa" } }), "autofit: fixed widths");
  if (kind === "window") return setTable(() => ({ layout: null, width: { w: 5000, type: "pct" }, grid: grid.map((w) => Math.round((w * textWidth) / sum)) }), "autofit: window");
  // Contents: the table laid out freely off-screen, column by column
  const dom = view.nodeDOM(at.pos);
  if (!dom) return false;
  const probe = dom.cloneNode(true);
  probe.querySelector("colgroup")?.remove();
  Object.assign(probe.style, { position: "absolute", left: "-99999px", top: "0", width: "auto", tableLayout: "auto", marginLeft: "0" });
  probe.querySelectorAll("td").forEach((td) => (td.style.width = ""));
  view.dom.append(probe);
  const need = Array(grid.length).fill(0);
  const { map } = at;
  const tds = [...probe.querySelectorAll(":scope > tbody > tr > td")];
  const offs = [...new Set(map.map)].sort((a, b) => a - b);
  // Single-column cells say what their column needs
  tds.forEach((td, i) => {
    const r = map.findCell(offs[i]);
    if (r.right - r.left !== 1) return;
    need[r.left] = Math.max(need[r.left], td.getBoundingClientRect().width);
  });
  probe.remove();
  const scale = view.dom.getBoundingClientRect().width / (view.dom.offsetWidth || 1) || 1;
  let out = need.map((px, i) => (px > 0 ? Math.ceil((px / scale) * TW) + 15 : grid[i]));
  const total = out.reduce((s, w) => s + w, 0);
  if (total > textWidth) out = out.map((w) => Math.max(200, Math.round((w * textWidth) / total)));
  return setTable(() => ({ layout: null, width: null, grid: out }), "autofit: contents");
}

/** Cell alignment: vertical (top, center, bottom) and the paragraphs' horizontal alignment. */
export function alignCells(v, h) {
  const view = viewOf();
  const cells = selectedCells(view.state);
  if (!cells.length) return false;
  const tr = view.state.tr;
  for (const c of cells) {
    tr.setNodeMarkup(c.pos, null, { ...c.node.attrs, valign: v === "top" ? null : v });
    c.node.descendants((n, p) => {
      if (n.type === schema.nodes.paragraph) tr.setNodeMarkup(c.pos + 1 + p, null, { ...n.attrs, align: h === "left" ? null : h });
      return n.type !== schema.nodes.paragraph;
    });
  }
  return run(tr, `cell alignment ${v} ${h}`);
}

/**
 * Borders (PAG-TBL-008): applies `kind` (all, outside, inside, none, top, bottom, left, right,
 * insideH, insideV) with line `b` to the selected cells. Whole-table selections (or the
 * cursor in a single cell for "all"/"outside"… of the table) set the cells' own borders.
 */
export function applyBorders(kind, b) {
  const view = viewOf();
  const at = tableAt(view.state);
  if (!at) return false;
  const cells = selectedCells(view.state);
  const { rect } = at;
  const none = { val: "nil" };
  const tr = view.state.tr;
  for (const c of cells) {
    const r = c.rect;
    const edgesOf = {
      top: r.top === rect.top, bottom: r.bottom === rect.bottom, left: r.left === rect.left, right: r.right === rect.right,
    };
    const now = tr.doc.nodeAt(c.pos);
    const cur = { ...(now.attrs.borders ?? {}) };
    const set = (side, value) => (cur[side] = value);
    for (const side of ["top", "bottom", "left", "right"]) {
      const outer = edgesOf[side];
      const inner = !outer;
      const horizontal = side === "top" || side === "bottom";
      if (kind === "all") set(side, b);
      else if (kind === "none") set(side, none);
      else if (kind === "outside" && outer) set(side, b);
      else if (kind === "inside" && inner) set(side, b);
      else if (kind === side && outer) set(side, b);
      else if (kind === "insideH" && inner && horizontal) set(side, b);
      else if (kind === "insideV" && inner && !horizontal) set(side, b);
    }
    tr.setNodeMarkup(c.pos, null, { ...now.attrs, borders: cur });
  }
  // Neighbours outside the selection: their side facing it agrees (a border is shared)
  const { map, start } = at;
  const touches = { top: ["outside", "all", "none", "top"], bottom: ["outside", "all", "none", "bottom"], left: ["outside", "all", "none", "left"], right: ["outside", "all", "none", "right"] };
  const opposite = { top: "bottom", bottom: "top", left: "right", right: "left" };
  const value = kind === "none" ? none : b;
  const done = new Set();
  const neighbour = (r, c, side) => {
    if (r < 0 || c < 0 || r >= map.height || c >= map.width) return;
    const o = map.map[r * map.width + c];
    if (done.has(`${o}:${side}`)) return;
    done.add(`${o}:${side}`);
    const cell = tr.doc.nodeAt(start + o); // attribute changes keep positions
    tr.setNodeMarkup(start + o, null, { ...cell.attrs, borders: { ...(cell.attrs.borders ?? {}), [side]: value } });
  };
  for (const side of ["top", "bottom", "left", "right"]) {
    if (!touches[side].includes(kind)) continue;
    for (let i = side === "top" || side === "bottom" ? rect.left : rect.top; i < (side === "top" || side === "bottom" ? rect.right : rect.bottom); i++) {
      if (side === "top") neighbour(rect.top - 1, i, opposite[side]);
      if (side === "bottom") neighbour(rect.bottom, i, opposite[side]);
      if (side === "left") neighbour(i, rect.left - 1, opposite[side]);
      if (side === "right") neighbour(i, rect.right, opposite[side]);
    }
  }
  return run(tr, `borders ${kind}`);
}

/** Shading of the selected cells (PAG-TBL-008); null removes it. */
export function shadeCells(hex) {
  return setCells(() => ({ shd: hex ? { fill: hex, raw: null } : null }), `shading ${hex ?? "none"}`);
}

/** Applies a table style (an entry of galleryTableStyles; null: the plain normal table). */
export function applyTableStyle(ref) {
  const view = viewOf();
  const at = tableAt(view.state);
  if (!at) return false;
  const tr = view.state.tr;
  let id = null;
  if (ref) {
    const e = ensureTableStyle(tr.doc, ref);
    if (e.styles) tr.setDocAttribute("styles", e.styles);
    id = e.id;
  }
  tr.setNodeMarkup(at.pos, null, { ...at.node.attrs, style: id });
  return run(tr, `table style ${id ?? "none"}`);
}

/** Table Style Options: header row, total row, banded rows… (PAG-TBL-007). */
export function setLook(key2, on) {
  return setTable((a) => ({ look: { ...DEFAULT_LOOK, ...(a.look ?? {}), [key2]: on } }), `table look ${key2} ${on}`);
}

/* ---------- keys ---------- */

/** Tab: the next cell; in the last cell a new row (PAG-TBL-002). Shift+Tab: the previous cell. */
function tabKey(dir) {
  return (state, dispatch) => {
    if (!isInTable(state)) return false;
    if (goToNextCell(dir)(state, dispatch)) return true;
    if (dir < 0) return true;
    if (!dispatch) return true;
    const rect = selectedRect(state);
    const tr = state.tr;
    addRow(tr, rect, rect.map.height);
    const table = tr.doc.nodeAt(rect.tableStart - 1);
    const lastRow = table.lastChild;
    let pos = rect.tableStart - 1 + table.nodeSize - 1 - lastRow.nodeSize + 1;
    tr.setSelection(TextSelection.near(tr.doc.resolve(pos + 1)));
    dispatch(tr.scrollIntoView());
    log.debug("row added by Tab in the last cell");
    return true;
  };
}

/** Enter at the start of a table that begins the document or a cell: a paragraph before it. */
function enterBefore(state, dispatch) {
  const { $from, empty } = state.selection;
  if (!empty || $from.parentOffset !== 0) return false;
  let d = $from.depth;
  while (d > 0 && $from.node(d).type !== schema.nodes.table_cell) d--;
  if (d < 3) return false;
  const table = $from.node(d - 2);
  const tablePos = $from.before(d - 2);
  const container = $from.node(d - 3);
  const index = $from.index(d - 3);
  if (index !== 0) return false;
  const first = table.firstChild.firstChild;
  if ($from.before(d) !== tablePos + 2 || $from.pos !== $from.start(d) + 1 || container.child(0) !== table || first.firstChild !== $from.parent) return false;
  if (dispatch) {
    const tr = state.tr.insert(tablePos, schema.nodes.paragraph.create());
    tr.setSelection(TextSelection.create(tr.doc, tablePos + 1));
    dispatch(tr.scrollIntoView());
  }
  return true;
}

/** Backspace or Delete with the whole table selected removes it; otherwise cells are emptied. */
function deleteWhole(state, dispatch) {
  const sel = state.selection;
  if (!(sel instanceof CellSelection)) return false;
  const rect = selectedRect(state);
  if (rect.top === 0 && rect.left === 0 && rect.bottom === rect.map.height && rect.right === rect.map.width && sel.isRowSelection() && sel.isColSelection()) {
    return deleteTable(state, dispatch);
  }
  return false;
}

/** Keys for tables (they go before the text's keys). */
export function tableKeys() {
  return {
    Tab: tabKey(1),
    "Shift-Tab": tabKey(-1),
    "Mod-Tab": (state, dispatch) => {
      if (!isInTable(state)) return false;
      dispatch?.(state.tr.insertText("\t").scrollIntoView());
      return true;
    },
    Enter: enterBefore,
    Backspace: deleteWhole,
    Delete: deleteWhole,
  };
}

export { isInTable, Selection };
