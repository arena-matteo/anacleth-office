// Anacleth Scribe: pages (stage 7e). Print Layout view (PAG-UI-003): sheets of paper with
// margins, headers and footers (PAG-LAY-003/005/006/010/011); page, column and section breaks
// (PAG-LAY-001/002); Draft view (PAG-UI-004); zoom (PAG-UI-009).
//
// How it works: the text stays one ProseMirror document laid out as one column. The sheets are
// drawn behind it, and where a page ends a "gap" widget (an empty block) pushes what follows to
// the text area of the next sheet: between paragraphs, or inside a paragraph at the start of the
// first line that no longer fits. Positions are measured in "natural" coordinates (as if no gap
// were there), the breaks are chosen like a word processor does (widow and orphan control, keep
// with next, keep lines together, page break before, manual breaks, section starts), then the gap
// heights are set so that each continuation lands on the top margin of its sheet.
import { Plugin, PluginKey } from "../../vendor/prosemirror-state/index.js";
import { Decoration, DecorationSet } from "../../vendor/prosemirror-view/index.js";
import { DOMSerializer, Node as PMNode } from "../../vendor/prosemirror-model/index.js";
import { t } from "../i18n.js";
import { logger } from "../log.js";
import { effectiveParagraph, formatNumber } from "./lists.js";
import { TableMap } from "../../vendor/prosemirror-tables/index.js";
import { styleStaticTables } from "./tables.js";
import { floatRects, layoutImages, placeStaticImages } from "./images.js";
import { editingHolder, noteElement, openNote, refsOf as noteRefsOf } from "./notes.js";
import { docTextStyle, schema } from "./schema.js";

const log = logger("scribe-layout");

/** Twips per CSS pixel (1440 twips = 1 inch = 96 px). */
export const TW = 15;
/** A new document's section: A4, margins 2.5 cm top and 2 cm the others (files/docx_sections.rs). */
export const DEFAULT_SECT = {
  type: "nextPage", w: 11906, h: 16838, orient: "portrait", code: null, top: 1417, right: 1134, bottom: 1134, left: 1134, header: 708, footer: 708, gutter: 0,
  titlePg: false, pgFmt: null, pgStart: null, vAlign: null, cols: null, hdr: {}, ftr: {},
};
const GAP = 18; // px between sheets
const PAD = 26; // px above the first sheet and below the last
const DRAFT_PAD = 24; // px around the text in Draft view

const layoutKey = new PluginKey("layout");
const sectKey = new PluginKey("sections");

let mode = "print"; // "print" | "draft"
let zoom = 1;
let host = null; // {desk, pages, sheets, mount}
let view = null;
let last = { pages: [], breaks: [], total: 0 }; // the last layout
let gapStyle = null;
const listeners = [];

/* ---------- sections ---------- */

export const sectOf = (v) => ({ ...DEFAULT_SECT, ...(v && typeof v === "object" ? v : {}), hdr: { ...(v?.hdr ?? {}) }, ftr: { ...(v?.ftr ?? {}) } });

const sectCache = new WeakMap();
/** The document's sections: [{sect, from, to, at}] with block indexes [from, to) and `at` = the
 *  position of the paragraph that holds the section break (null for the final section). */
export function sectionsOf(doc) {
  let out = sectCache.get(doc);
  if (out) return out;
  out = [];
  let from = 0;
  doc.forEach((node, pos, i) => {
    if (node.type === schema.nodes.paragraph && node.attrs.sect) {
      out.push({ sect: sectOf(node.attrs.sect), from, to: i + 1, at: pos });
      from = i + 1;
    }
  });
  if (from < doc.childCount || !out.length) out.push({ sect: sectOf(doc.attrs.sect), from, to: doc.childCount, at: null });
  else out[out.length - 1] = { ...out[out.length - 1], sect: sectOf(doc.attrs.sect), final: true };
  sectCache.set(doc, out);
  return out;
}

/** Index of the section that holds block `i`. */
export function sectionIndexAt(doc, i) {
  const secs = sectionsOf(doc);
  const k = secs.findIndex((s) => i < s.to);
  return k < 0 ? secs.length - 1 : k;
}

/** Sizes in px of a section. Negative top/bottom margins are "exact": the header never pushes. */
export function geometry(s) {
  return {
    pw: s.w / TW,
    ph: s.h / TW,
    top: Math.abs(s.top) / TW,
    bottom: Math.abs(s.bottom) / TW,
    exactTop: s.top < 0,
    exactBottom: s.bottom < 0,
    left: (s.left + (s.gutter || 0)) / TW,
    right: s.right / TW,
    header: s.header / TW,
    footer: s.footer / TW,
  };
}

/** Horizontal placement: every section's text is centred like its sheet in the widest sheet. */
const horizCache = new WeakMap();
function horizontal(doc) {
  let h = horizCache.get(doc);
  if (h) return h;
  const secs = sectionsOf(doc);
  const gs = secs.map((x) => geometry(x.sect));
  const maxW = Math.max(...gs.map((g) => g.pw));
  const pads = gs.map((g) => ({ l: (maxW - g.pw) / 2 + g.left, r: (maxW - g.pw) / 2 + g.right }));
  const uniform = pads.every((p) => Math.abs(p.l - pads[0].l) < 0.01 && Math.abs(p.r - pads[0].r) < 0.01);
  h = { maxW, pads, uniform };
  horizCache.set(doc, h);
  return h;
}

/** Header and footer references in force for each section (missing ones link to the previous). */
function refsOf(doc) {
  const out = [];
  let prev = { hdr: {}, ftr: {} };
  for (const s of sectionsOf(doc)) {
    const r = { hdr: { ...prev.hdr, ...s.sect.hdr }, ftr: { ...prev.ftr, ...s.sect.ftr } };
    out.push(r);
    prev = r;
  }
  return out;
}

/* ---------- headers and footers as shown on the sheets ---------- */

const hfNodes = new WeakMap(); // content array → ProseMirror fragment
function hfFragment(content) {
  let f = hfNodes.get(content);
  if (!f) {
    try {
      const d = PMNode.fromJSON(schema, { type: "doc", content: content?.length ? content : [{ type: "paragraph" }] });
      f = d.content;
    } catch (e) {
      log.warn(`header or footer unreadable: ${e}`);
      f = PMNode.fromJSON(schema, { type: "doc", content: [{ type: "paragraph" }] }).content;
    }
    hfNodes.set(content, f);
  }
  return f;
}

/** Formats a page number as the section asks (PAG-LAY-011). */
export function pageLabel(n, fmt) {
  if (fmt === "numberInDash") return `- ${n} -`;
  return formatNumber(n, fmt || "decimal") || String(n);
}

/** Fills the page fields of a header or footer (or any element) for one page. */
export function fillFields(el, page, total) {
  for (const f of el.querySelectorAll(".pm-field")) fillField(f, page, total);
}
function fillField(f, page, total) {
  const kind = (f.dataset.instr || "").trim().split(/\s+/)[0].toUpperCase();
  const text = kind === "PAGE" ? pageLabel(page.number, page.fmt) : kind === "NUMPAGES" ? String(total) : kind === "SECTIONPAGES" ? String(page.sectionPages ?? total) : null;
  const box = f.querySelector(".pm-field-r") ?? f;
  if (text !== null && box.textContent !== text) box.textContent = text;
}

/** A header or footer for display: its content, rendered as the text is. */
function hfElement(doc, id, width) {
  const box = document.createElement("div");
  box.className = "scribe-text hf-text";
  box.setAttribute("style", `${docTextStyle(doc.attrs)};width:${width}px`);
  const entry = id ? doc.attrs.hf?.[id] : null;
  if (entry) {
    const frag = hfFragment(entry.content);
    box.append(DOMSerializer.fromSchema(schema).serializeFragment(frag));
    styleStaticTables(doc, frag, box);
  }
  return box;
}

let measureBox = null;
const hfHeights = new Map(); // `${id}|${width}|${version}` → px
let hfVersion = new WeakMap(); // hf object → number
let hfCounter = 0;
function hfHeight(doc, id, width) {
  if (!id || !doc.attrs.hf?.[id]) return 0;
  const hf = doc.attrs.hf;
  if (!hfVersion.has(hf)) hfVersion.set(hf, ++hfCounter);
  const key = `${id}|${width.toFixed(1)}|${hfVersion.get(hf)}|${doc.attrs.styles?.length ?? 0}`;
  if (hfHeights.has(key)) return hfHeights.get(key);
  if (!measureBox) {
    measureBox = document.createElement("div");
    measureBox.className = "hf-measure";
    host.sheets.append(measureBox);
  }
  const el = hfElement(doc, id, width);
  measureBox.replaceChildren(el);
  const h = el.getBoundingClientRect().height / scaleNow();
  measureBox.replaceChildren();
  hfHeights.set(key, h);
  if (hfHeights.size > 400) hfHeights.clear();
  return h;
}

/* ---------- footnotes (notes.js) ---------- */

/** Room above the footnotes: the separator line and its space. */
const NOTE_SEP = 14;
const noteHeights = new Map(); // content JSON | width | label → px
function noteHeight(doc, id, width, label) {
  const note = doc.attrs.notes?.foot?.[id];
  const k = `${JSON.stringify(note?.content ?? null)}|${width.toFixed(1)}|${label}|${doc.attrs.styles?.length ?? 0}`;
  if (noteHeights.has(k)) return noteHeights.get(k);
  if (!measureBox) {
    measureBox = document.createElement("div");
    measureBox.className = "hf-measure";
    host.sheets.append(measureBox);
  }
  const el = noteElement(doc, "foot", id, label);
  el.setAttribute("style", `${docTextStyle(doc.attrs)};width:${width}px`);
  measureBox.replaceChildren(el);
  const h = el.getBoundingClientRect().height / scaleNow();
  measureBox.replaceChildren();
  noteHeights.set(k, h);
  if (noteHeights.size > 600) noteHeights.clear();
  return h;
}

/** Footnote areas at the bottom of the pages (on the overlay, above the sheets). */
function drawNotes(res, scale) {
  const doc = view.state.doc;
  const labels = new Map(noteRefsOf(doc).filter((r) => r.kind === "foot").map((r) => [r.id, r.label]));
  for (const p of res.pages) {
    if (p.blank || !p.foot?.length) continue;
    const g = p.g;
    const box = document.createElement("div");
    box.className = "pm-notes";
    box.setAttribute("style", `${docTextStyle(doc.attrs)};position:absolute;left:${p.x + g.left}px;width:${g.pw - g.left - g.right}px;padding:0;margin:0;min-height:0`);
    box.append(Object.assign(document.createElement("div"), { className: "pm-note-sep" }));
    for (const id of p.foot) box.append(editingHolder("foot", id) ?? noteElement(doc, "foot", id, labels.get(id) ?? ""));
    host.overlay.append(box);
    const h = box.getBoundingClientRect().height / scale;
    box.style.top = `${p.top + g.ph - p.bottomEff - h}px`;
    box.addEventListener("dblclick", (e) => {
      const n = e.target.closest(".pm-note:not(.pm-note-edit)");
      if (!n) return;
      e.preventDefault();
      openNote(n.dataset.kind, n.dataset.id);
    });
  }
}

/* ---------- plugins ---------- */

function gapWidget(k, b) {
  return () => {
    // Between two rows of a table: a row of its own (the cells' columns it can span)
    if (b.row) {
      const tr = document.createElement("tr");
      tr.className = "pm-gap pm-gap-row";
      tr.dataset.gap = String(k);
      tr.contentEditable = "false";
      const td = document.createElement("td");
      td.className = "pm-gap-cell";
      td.colSpan = Math.max(1, b.row.cols);
      tr.append(td);
      return tr;
    }
    const s = document.createElement("span");
    s.className = "pm-gap";
    s.dataset.gap = String(k);
    s.contentEditable = "false";
    return s;
  };
}

function gapDecorations(doc, breaks) {
  const decos = [];
  // Rows divided across pages: their cells are cut between the pages (see place)
  const cutRows = new Map();
  for (const b of breaks) if (b.cut !== undefined && b.cutRow !== undefined) cutRows.set(b.cutRow, b.cut);
  for (const [rowPos, id] of cutRows) {
    const row = doc.nodeAt(rowPos);
    row?.forEach((cell, off) => {
      const at = rowPos + 1 + off;
      decos.push(Decoration.node(at, at + cell.nodeSize, { "data-cut": String(id) }));
    });
  }
  breaks.forEach((b, k) => {
    const kind = b.row ? `r${b.row.cols}` : b.inCell ? "c" : "";
    decos.push(Decoration.widget(b.pos, gapWidget(k, b), { side: -1, key: `gap${k}${kind}`, ignoreSelection: true, marks: [] }));
    // After a manual break the first paragraph of the page loses its space before
    const node = b.hard ? doc.nodeAt(b.pos) : null;
    if (node?.isBlock) decos.push(Decoration.node(b.pos, b.pos + node.nodeSize, { class: "pm-pagetop" }));
  });
  return DecorationSet.create(doc, decos);
}

/** Section breaks with the formatting marks (and always in Draft view). */
function sectionMarks(doc) {
  const decos = [];
  doc.forEach((node, pos) => {
    if (node.type !== schema.nodes.paragraph || !node.attrs.sect) return;
    const type = sectOf(node.attrs.sect).type;
    decos.push(
      Decoration.widget(
        pos + node.nodeSize - 1,
        () => {
          const s = document.createElement("span");
          s.className = "pm-sectbreak";
          s.contentEditable = "false";
          s.dataset.label = t(`scribe.break.sect.${["continuous", "evenPage", "oddPage", "nextColumn"].includes(type) ? type : "nextPage"}`);
          return s;
        },
        { side: 2, key: `sect:${type}`, ignoreSelection: true, marks: [] },
      ),
    );
  });
  return decos;
}

/** Gaps where the pages break; the widths of sections that differ. */
export function layoutPlugin() {
  return new Plugin({
    key: layoutKey,
    state: {
      init: (_c, state) => ({ gaps: DecorationSet.empty, sects: DecorationSet.create(state.doc, sectionMarks(state.doc)) }),
      apply(tr, value, _old, state) {
        const meta = tr.getMeta(layoutKey);
        let gaps = value.gaps;
        if (meta?.breaks) gaps = mode === "print" ? gapDecorations(state.doc, meta.breaks) : DecorationSet.empty;
        else if (tr.docChanged) gaps = gaps.map(tr.mapping, tr.doc);
        const sects = tr.docChanged ? DecorationSet.create(state.doc, sectionMarks(state.doc)) : value.sects;
        return { gaps, sects };
      },
    },
    props: {
      decorations(state) {
        const v = layoutKey.getState(state);
        return v.gaps.find().length ? v.gaps : null;
      },
      attributes(state) {
        if (mode === "draft") {
          const g = geometry(sectionsOf(state.doc)[0].sect);
          return { style: `width:${g.pw - g.left - g.right + 2 * DRAFT_PAD}px;padding-left:${DRAFT_PAD}px;padding-right:${DRAFT_PAD}px`, class: "draft" };
        }
        const h = horizontal(state.doc);
        const pad = h.uniform ? h.pads[0] : { l: 0, r: 0 };
        return { style: `width:${h.maxW}px;padding-left:${pad.l}px;padding-right:${pad.r}px`, class: "print" };
      },
    },
    view(v) {
      view = v;
      schedule();
      return {
        update(v2, prev) {
          view = v2;
          const meta = v2.state.doc !== prev.doc;
          if (meta || v2.state.doc.attrs !== prev.doc.attrs) schedule();
        },
        destroy() {},
      };
    },
  });
}

/** Section breaks shown, and the text of sections of another width placed under their sheet. */
export function sectionsPlugin() {
  return new Plugin({
    key: sectKey,
    props: {
      decorations(state) {
        const decos = layoutKey.getState(state)?.sects;
        const h = horizontal(state.doc);
        if (h.uniform || mode === "draft") return decos;
        const secs = sectionsOf(state.doc);
        const nodes = [];
        let k = 0;
        state.doc.forEach((node, pos, i) => {
          while (i >= secs[k].to) k++;
          const p = h.pads[k];
          nodes.push(Decoration.node(pos, pos + node.nodeSize, { style: `padding-left:${p.l}px;padding-right:${p.r}px` }));
        });
        return DecorationSet.create(state.doc, [...nodes, ...decos.find()]);
      },
    },
  });
}

/* ---------- measuring ---------- */

/** Screen pixels per layout pixel (the zoom, as the browser applied it). */
function scaleNow() {
  if (!view) return zoom;
  const r = view.dom.getBoundingClientRect();
  return view.dom.offsetWidth > 0 && r.width > 0 ? r.width / view.dom.offsetWidth : zoom;
}

/** The frame around the pages has their size at the current zoom (the pages are scaled). */
function sizeFrame() {
  const f = host.frame;
  const w = host.pages.offsetWidth;
  const h = host.pages.offsetHeight;
  f.style.width = `${w * zoom}px`;
  f.style.height = `${h * zoom + (mode === "draft" ? 60 : 0)}px`;
  host.pages.style.transform = zoom === 1 ? "" : `scale(${zoom})`;
}

/** Line boxes of a paragraph: [{top, bottom, x, y}] in root coordinates (natural), with the
 *  screen point of the line's start. */
function lineBoxes(dom, ctx, skip) {
  const range = document.createRange();
  range.selectNodeContents(dom);
  const rects = [...range.getClientRects()].filter((r) => r.height > 0.5 && !skip.some((s) => Math.abs(s.top - r.top) < 0.5 && Math.abs(s.height - r.height) < 0.5));
  rects.sort((a, b) => a.top - b.top || a.left - b.left);
  const lines = [];
  for (const r of rects) {
    const top = ctx.Y(r.top);
    const bottom = ctx.Y(r.bottom);
    const cur = lines[lines.length - 1];
    if (cur && top < cur.bottom - 1 && bottom > cur.top + 1) {
      cur.top = Math.min(cur.top, top);
      cur.bottom = Math.max(cur.bottom, bottom);
      if (r.left < cur.sx) {
        cur.sx = r.left;
        cur.sy = (r.top + r.bottom) / 2;
      }
    } else lines.push({ top, bottom, sx: r.left, sy: (r.top + r.bottom) / 2, screenTop: r.top });
  }
  return lines;
}

/** Document position where a line starts (the first character whose box is on that line),
 *  found in the text itself: it works for lines outside the visible part of the window. */
function posAtLine(v, dom, line) {
  const walker = document.createTreeWalker(dom, NodeFilter.SHOW_TEXT);
  const range = document.createRange();
  const onOrBelow = (node, i) => {
    range.setStart(node, i);
    range.setEnd(node, i + 1);
    const r = [...range.getClientRects()].find((x) => x.height > 0.5);
    return r ? r.top >= line.screenTop - 1 : false;
  };
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    if (n.parentElement?.closest(".pm-gap, .pm-num, .pm-mark, [contenteditable=false]")) continue;
    const len = n.data.length;
    if (!len) continue;
    range.selectNodeContents(n);
    const rects = [...range.getClientRects()].filter((x) => x.height > 0.5);
    if (!rects.length || rects[rects.length - 1].bottom <= line.screenTop + 1) continue;
    // Binary search for the first character on (or below) the line
    let lo = 0;
    let hi = len - 1;
    let found = -1;
    while (lo <= hi) {
      const m = (lo + hi) >> 1;
      if (onOrBelow(n, m)) {
        found = m;
        hi = m - 1;
      } else lo = m + 1;
    }
    if (found < 0) continue;
    try {
      return v.posAtDOM(n, found);
    } catch {
      break;
    }
  }
  const p = v.posAtCoords({ left: line.sx + 1, top: line.sy });
  return p ? p.pos : null;
}

/** Breaks inside the cells of a row share the row's number (`cut`) and position (`cutRow`). */
function assignCuts(doc, breaks) {
  const ids = new Map();
  for (const b of breaks) {
    if (!b.inCell) continue;
    const $p = doc.resolve(b.pos);
    let d = $p.depth;
    while (d > 0 && $p.node(d).type !== schema.nodes.table_row) d--;
    if (d <= 0) continue;
    const rowPos = $p.before(d);
    if (!ids.has(rowPos)) ids.set(rowPos, ids.size);
    b.cut = ids.get(rowPos);
    b.cutRow = rowPos;
  }
}

/** Chooses where the pages break. */
function paginate(v) {
  const { doc } = v.state;
  const root = v.dom;
  const rr = root.getBoundingClientRect();
  const scale = scaleNow();
  const Y = (y) => (y - rr.top) / scale;
  // The gaps are at zero height while the pages are measured (see run): positions are natural
  const ctx = { Y };
  // (floating pictures are not lines of text)
  const skipRects = floatRects(root);

  const secs = sectionsOf(doc);
  const refs = refsOf(doc);
  const hz = horizontal(doc);
  const pages = [];
  const breaks = [];
  let cur = null;
  let placed = []; // blocks on the current page: {i, pos, top, keepNext}

  // Footnote references (natural positions) and the room their notes take on a page
  const footRefs = [];
  {
    const labels = new Map(noteRefsOf(doc).filter((r) => r.kind === "foot").map((r) => [r.id, r.label]));
    for (const el of root.querySelectorAll('.pm-noteref[data-kind="foot"]')) {
      const id = el.dataset.id;
      if (!doc.attrs.notes?.foot?.[id]) continue;
      const r = el.getBoundingClientRect();
      footRefs.push({ id, y: Y(r.top), label: labels.get(id) ?? "" });
    }
    footRefs.sort((a, b) => a.y - b.y);
  }
  const notesRoom = (start, height, width) => {
    let room = 0;
    let ids = [];
    for (let k = 0; k < 6; k++) {
      const end = start + height - room;
      ids = [...new Set(footRefs.filter((f) => f.y >= start - 0.5 && f.y < end).map((f) => f.id))];
      const next = ids.length ? NOTE_SEP + ids.reduce((sum, id) => sum + noteHeight(doc, id, width, footRefs.find((f) => f.id === id).label), 0) : 0;
      if (Math.abs(next - room) < 0.5) {
        room = next;
        break;
      }
      room = next;
    }
    return { room: Math.min(room, height * 0.75), ids };
  };

  const newPage = (start, s, firstOfSection, parity = null) => {
    const prev = pages[pages.length - 1];
    const sect = secs[s].sect;
    let number = prev ? prev.number + 1 : 1;
    if (firstOfSection && sect.pgStart !== null && sect.pgStart !== undefined) number = sect.pgStart;
    if (parity && (number % 2 === 0) !== (parity === "even")) {
      // A blank page so the section starts on an even or odd page (PAG-LAY-001)
      pages.push(pageRecord(s, number, firstOfSection, true));
      number += 1;
      firstOfSection = false;
    }
    const p = pageRecord(s, number, firstOfSection, false);
    p.start = start;
    p.limit = start + p.height;
    if (footRefs.length) p.limit -= notesRoom(start, p.height, p.g.pw - p.g.left - p.g.right).room;
    pages.push(p);
    cur = p;
    placed = [];
  };
  const pageRecord = (s, number, firstOfSection, blank) => {
    const sect = secs[s].sect;
    const g = geometry(sect);
    const kind = sect.titlePg && firstOfSection ? "first" : doc.attrs.evenOdd && number % 2 === 0 ? "even" : "default";
    const hdr = refs[s].hdr[kind] ?? null;
    const ftr = refs[s].ftr[kind] ?? null;
    const tw = g.pw - g.left - g.right;
    const hh = hfHeight(doc, hdr, tw);
    const fh = hfHeight(doc, ftr, tw);
    const topEff = g.exactTop ? g.top : Math.max(g.top, g.header + hh);
    const bottomEff = g.exactBottom ? g.bottom : Math.max(g.bottom, g.footer + fh);
    return { s, g, number, fmt: sect.pgFmt, kind, hdr, ftr, topEff, bottomEff, height: Math.max(24, g.ph - topEff - bottomEff), blank, firstOfSection, x: (hz.maxW - g.pw) / 2 };
  };
  // A break before block entry `b` (keeping "keep with next" paragraphs above it together)
  const breakBefore = (b, s, firstOfSection = false, parity = null, hard = false) => {
    let k = placed.indexOf(b);
    if (k < 0) k = placed.length;
    while (!hard && k > 1 && placed[k - 1].keepNext && !placed[k - 1].split) k--;
    const first = k < placed.length ? placed[k] : b;
    const moved = placed.slice(k);
    breaks.push(hard ? { pos: first.pos, page: -1, hard: true } : { pos: first.pos, page: -1 });
    const ref = breaks[breaks.length - 1];
    newPage(first.start, s, firstOfSection, parity);
    ref.page = pages.length - 1;
    placed = moved.length ? moved : [];
  };

  /**
   * A table across pages (PAG-TBL-006/010): rows that do not fit go to the next page, a row
   * that may break across pages is divided line by line in each cell, and the header rows
   * are repeated at the top of every page the table continues on.
   */
  const tableBreaks = (node, at, dom, b, s) => {
    const map = TableMap.get(node);
    const trs = [...dom.querySelectorAll(":scope > tbody > tr")].filter((x) => !x.classList.contains("pm-gap"));
    if (trs.length !== node.childCount) {
      if (placed.length > 1) breakBefore(b, s);
      return;
    }
    const rowPos = [];
    let rp = at + 1;
    node.forEach((row) => {
      rowPos.push(rp);
      rp += row.nodeSize;
    });
    const rows = trs.map((tr) => {
      const r = tr.getBoundingClientRect();
      return { top: ctx.Y(r.top), bottom: ctx.Y(r.bottom) };
    });
    let head = 0;
    while (head < node.childCount && node.child(head).attrs.header) head++;
    const headH = head > 0 && head < node.childCount ? rows[head - 1].bottom - rows[0].top : 0;
    // Columns a break row can span at row i (those not held by cells from rows above)
    const freeCols = (i) => {
      let n = 0;
      for (let c = 0; c < map.width; c++) if (map.findCell(map.map[i * map.width + c]).top === i) n++;
      return n;
    };
    let first = 0; // first row of the table on the current page
    const tableFirstOnPage = () => placed.length === 1 && placed[0].i === b.i;
    let moved = false;
    // The whole table to the next page (once)
    const moveTable = () => {
      if (moved || tableFirstOnPage()) return false;
      moved = true;
      breakBefore(b, s);
      return true;
    };
    for (let i = 0; i < node.childCount; i++) {
      if (rows[i].bottom <= cur.limit + 0.5) continue;
      // Row i does not fit. The header rows stay with (the start of) the first row after them
      const row = node.child(i);
      if (first === 0 && head > 0 && i <= head) {
        const keep = i < head || row.attrs.cantSplit || !splitRow(node, i, at, rowPos[i], trs[i], b, s, headH, true);
        if (keep && moveTable()) {
          i = -1;
          continue;
        }
      }
      const atTop = i === first && (first > 0 || tableFirstOnPage());
      const cols = freeCols(i);
      if (!atTop && cols > 0 && (row.attrs.cantSplit || !splitRow(node, i, at, rowPos[i], trs[i], b, s, headH, true))) {
        if (i === 0 && moveTable()) {
          i = -1;
          continue;
        }
        // The whole row moves to the next page
        breaks.push({ pos: rowPos[i], page: pages.length, row: { cols }, headOf: headH ? at : null, headH, headRows: head });
        newPage(rows[i].top, s, false);
        cur.limit -= headH;
        placed = [{ ...b, start: rows[i].top, split: true }];
        b.split = true;
        first = i;
        i -= 1; // the same row, against the new page
        continue;
      }
      // Divided across the page (as many pages as it needs)
      splitRow(node, i, at, rowPos[i], trs[i], b, s, headH, false, head);
      first = i + 1;
    }
  };

  /** Divides row i at the page end, cell by cell; `probe` only says whether anything fits. */
  const splitRow = (node, i, at, rowAt, trEl, b, s, headH, probe, headRows = 0) => {
    const row = node.child(i);
    const cells = [];
    row.forEach((cell, off) => {
      const cpos = rowAt + 1 + off;
      const td = v.nodeDOM(cpos);
      if (!(td instanceof HTMLElement)) return;
      const units = []; // {top, bottom, pos} pieces that can start a page: blocks and their lines
      cell.forEach((blk, boff) => {
        const bpos = cpos + 1 + boff;
        const el = v.nodeDOM(bpos);
        if (!(el instanceof HTMLElement)) return;
        const r = el.getBoundingClientRect();
        const top = ctx.Y(r.top);
        const bottom = ctx.Y(r.bottom);
        if (blk.type === schema.nodes.table) {
          // A table in the cell goes on between its own rows (a gap row inside it)
          const nmap = TableMap.get(blk);
          let rp = bpos + 1;
          blk.forEach((nrow, _o, ri) => {
            const tr = v.nodeDOM(rp);
            if (tr instanceof HTMLElement) {
              const nr = tr.getBoundingClientRect();
              let cols = 0;
              for (let c = 0; c < nmap.width; c++) if (nmap.findCell(nmap.map[ri * nmap.width + c]).top === ri) cols++;
              const prev = units[units.length - 1];
              // (a row under cells that span from above cannot start a page)
              if (ri > 0 && cols === 0 && prev) prev.bottom = Math.max(prev.bottom, ctx.Y(nr.bottom));
              else units.push({ top: ri === 0 ? top : ctx.Y(nr.top), bottom: ctx.Y(nr.bottom), pos: ri === 0 ? bpos : rp, row: ri === 0 ? null : { cols } });
            }
            rp += nrow.nodeSize;
          });
          return;
        }
        if (blk.type !== schema.nodes.paragraph) {
          units.push({ top, bottom, pos: bpos });
          return;
        }
        const lines = lineBoxes(el, ctx, skipRects);
        if (!lines.length) {
          units.push({ top, bottom, pos: bpos });
          return;
        }
        lines.forEach((l, j) => units.push({ top: j === 0 ? Math.min(l.top, top) : l.top, bottom: l.bottom, pos: j === 0 ? bpos : null, line: l, el, para: bpos }));
      });
      if (units.length) cells.push({ td, units, from: 0 });
    });
    if (probe) {
      // Something of the row fits on this page (a first line of some cell)
      return cells.some((c) => c.units[0].bottom <= cur.limit + 0.5);
    }
    // Page after page, each cell continues where its text stopped. A cell's pieces are
    // measured in natural positions plus its `base` (where its continuation lands)
    for (const c of cells) c.base = 0;
    const lastOf = (c) => c.units[c.units.length - 1].bottom;
    for (let guard = 0; guard < 60; guard++) {
      const parts = [];
      for (const c of cells) {
        const n = c.units.length;
        let j = c.from;
        while (j < n && c.units[j].bottom + c.base <= cur.limit + 0.5) j++;
        // At least one piece per page (a line taller than the page)
        if (j < n && j === c.from && c.units[j].top + c.base <= cur.start + 4) j++;
        if (j >= n) {
          c.from = n;
          continue;
        }
        const u = c.units[j];
        const pos = u.pos ?? posAtLine(v, u.el, u.line);
        if (pos === null) {
          c.from = n;
          continue;
        }
        parts.push({ c, j, pos, top: u.top, row: u.row ?? null });
      }
      if (!parts.length) break;
      const page = pages.length;
      parts.forEach((p, k) => breaks.push({ pos: p.pos, page, inCell: true, ...(p.row ? { row: p.row } : {}), headOf: k === 0 && headH ? at : null, headH, headRows }));
      // The new page: the row ends with its longest continuation
      const rowEnd = Math.max(...cells.map(lastOf));
      const rest = Math.max(0, ...parts.map((p) => lastOf(p.c) - p.top));
      newPage(rowEnd - rest, s, false);
      cur.limit -= headH;
      b.split = true;
      placed = [{ ...b, start: cur.start, split: true }];
      for (const c of cells) if (!parts.some((p) => p.c === c)) c.from = c.units.length;
      for (const p of parts) {
        p.c.from = p.j;
        p.c.base = cur.start - p.top;
      }
      if (!cells.some((c) => c.from < c.units.length && lastOf(c) + c.base > cur.limit + 0.5)) break;
    }
    return true;
  };

  let pos = 0;
  let s = 0;
  let hardNext = false; // the previous paragraph ended with a page break
  for (let i = 0; i < doc.childCount; i++) {
    const node = doc.child(i);
    const at = pos;
    pos += node.nodeSize;
    let sectStart = false;
    while (i >= secs[s].to) {
      s++;
      sectStart = true;
    }
    const dom = v.nodeDOM(at);
    if (!(dom instanceof HTMLElement)) continue;
    const r = dom.getBoundingClientRect();
    const top = ctx.Y(r.top);
    const bottom = ctx.Y(r.bottom);
    const isPara = node.type === schema.nodes.paragraph;
    const eff = isPara ? effectiveParagraph(doc, node.attrs) : {};
    const mt = parseFloat(getComputedStyle(dom).marginTop) || 0;
    const prevEnd = placed.length ? placed[placed.length - 1].end : null;
    const b = { i, pos: at, start: prevEnd ?? top - mt, keepNext: !!eff.keepNext, split: false, end: bottom + (parseFloat(getComputedStyle(dom).marginBottom) || 0) };

    if (!cur) newPage(0, s, true);
    else if (sectStart && secs[s].sect.type !== "continuous") {
      const type = secs[s].sect.type;
      breakBefore(b, s, true, type === "evenPage" ? "even" : type === "oddPage" ? "odd" : null);
    } else if (hardNext || (eff.pageBreakBefore && placed.length)) breakBefore(b, s, false, null, true);
    hardNext = false;
    placed.push(b);

    // A break that ends the paragraph keeps the paragraph mark on this page (as Word 2013 and
    // later do): the next paragraph starts the new page
    const all = isPara ? pageBreaksIn(v, node, at, ctx) : [];
    const breaksInside = all.filter((x) => !x.atEnd);
    if (all.length > breaksInside.length) hardNext = true;
    if (bottom <= cur.limit + 0.5 && !breaksInside.length) continue;
    if (node.type === schema.nodes.table) {
      tableBreaks(node, at, dom, b, s);
      continue;
    }
    if (!isPara) {
      if (placed.length > 1) breakBefore(b, s);
      continue;
    }
    // Line by line
    const lines = lineBoxes(dom, ctx, skipRects);
    if (!lines.length) {
      if (placed.length > 1) breakBefore(b, s);
      continue;
    }
    // Line box edges: half way between the glyph boxes of two lines
    for (let j = 0; j < lines.length; j++) {
      lines[j].boxTop = j === 0 ? Math.min(lines[j].top, top) : (lines[j - 1].bottom + lines[j].top) / 2;
      lines[j].boxBottom = j === lines.length - 1 ? Math.max(lines[j].bottom, bottom) : (lines[j].bottom + lines[j + 1].top) / 2;
    }
    for (const fb of breaksInside) {
      const j = lines.findIndex((l) => l.top >= fb.bottom - 0.5);
      if (j >= 0) lines[j].forced = fb;
    }
    const widow = eff.widowControl !== false;
    let seg = 0; // first line of the paragraph on the current page
    let movedWhole = false;
    for (let j = 0; j < lines.length; j++) {
      if (lines[j].forced && !lines[j].done) {
        lines[j].done = true;
        breaks.push({ pos: lines[j].forced.after, page: pages.length });
        newPage(lines[j].boxTop, s, false);
        placed = [{ ...b, start: lines[j].boxTop, split: true }];
        b.split = true;
        seg = j;
        continue;
      }
      if (lines[j].boxBottom <= cur.limit + 0.5) continue;
      // Line j does not fit
      const firstHere = placed.length === 1 && placed[0].i === i;
      if (seg === 0 && !movedWhole && !firstHere && (eff.keepLines || (widow && j < 2) || j === 0)) {
        movedWhole = true;
        breakBefore(b, s);
        j = -1; // the same lines again, against the new page
        continue;
      }
      let L = j;
      const rest = lines.length - L;
      if (widow && rest === 1 && L - 1 - seg >= 2) L -= 1;
      if (L <= seg) L = seg + 1; // at least one line per page
      if (L >= lines.length) break;
      const bp = posAtLine(v, dom, lines[L]);
      if (bp === null || bp <= at + 1 || bp >= at + node.nodeSize - 1) {
        log.warn(`no break position in paragraph ${i} (line ${L} of ${lines.length}, got ${bp})`);
        break;
      }
      breaks.push({ pos: bp, page: pages.length });
      b.split = true;
      newPage(lines[L].boxTop, s, false);
      placed = [{ ...b, start: lines[L].boxTop }];
      seg = L;
      j = L;
    }
  }
  if (!pages.length) newPage(0, 0, true);
  // Endnotes after the last paragraph: on a new page when they do not fit
  const ends = root.querySelector(":scope > .pm-endnotes");
  if (ends && cur) {
    const r = ends.getBoundingClientRect();
    if (Y(r.top) + Math.min(40, Y(r.bottom) - Y(r.top)) > cur.limit + 0.5 && placed.length) {
      breaks.push({ pos: doc.content.size, page: pages.length });
      newPage(Y(r.top), s, false);
    }
  }
  // The footnotes of each page: those whose reference is on it
  const real = pages.filter((p) => !p.blank);
  real.forEach((p, k) => {
    const end = k + 1 < real.length ? real[k + 1].start : Infinity;
    p.foot = [...new Set(footRefs.filter((f) => f.y >= p.start - 0.5 && f.y < end).map((f) => f.id))];
  });
  // Pages of each section (SECTIONPAGES)
  const per = new Map();
  for (const p of pages) per.set(p.s, (per.get(p.s) ?? 0) + 1);
  for (const p of pages) p.sectionPages = per.get(p.s);
  breaks.sort((a, b) => a.pos - b.pos);
  assignCuts(doc, breaks);
  return { pages, breaks };
}

/** Page and column breaks of a paragraph: the natural bottom of each and the position after it. */
function pageBreaksIn(v, node, at, ctx) {
  const out = [];
  node.forEach((child, off) => {
    if (child.type !== schema.nodes.page_break) return;
    const el = v.nodeDOM(at + 1 + off);
    if (!(el instanceof HTMLElement)) return;
    out.push({ bottom: ctx.Y(el.getBoundingClientRect().bottom), after: at + 1 + off + 1, atEnd: off + child.nodeSize === node.content.size });
  });
  return out;
}

/* ---------- applying a layout ---------- */

let timer = null;
let running = false;
let rounds = 0;

/** Lays the pages out again soon (after the document or the view changed). */
export function schedule(now = false) {
  clearTimeout(timer);
  if (!view || !host) return;
  timer = setTimeout(run, now ? 0 : 20);
}

function sameBreaks(a, b) {
  const sig = (x) => `${x.pos}|${x.page}|${x.hard ? 1 : 0}|${x.row?.cols ?? ""}|${x.inCell ? 1 : 0}|${x.headOf ?? ""}|${x.headRows ?? ""}`;
  return a.length === b.length && a.every((x, i) => sig(x) === sig(b[i]));
}

function run() {
  if (!view || !host || running) return;
  running = true;
  try {
    host.pages.classList.toggle("draft", mode === "draft");
    if (mode === "draft") {
      if (last.breaks.length) view.dispatch(view.state.tr.setMeta(layoutKey, { breaks: [] }).setMeta("addToHistory", false));
      last = { pages: [], breaks: [], total: 0 };
      gapStyle.textContent = "";
      if (cutStyle) cutStyle.textContent = "";
      host.overlay.replaceChildren();
      host.sheets.replaceChildren(...(measureBox ? [measureBox] : []));
      host.pages.style.width = "";
      host.pages.style.height = "";
      host.mount.style.paddingTop = "";
      sizeFrame();
      notify();
      return;
    }
    const kept = gapStyle.textContent;
    gapStyle.textContent = ZERO_GAPS;
    let res;
    try {
      res = paginate(view);
    } catch (e) {
      gapStyle.textContent = kept;
      throw e;
    }
    const changed = !sameBreaks(res.breaks, last.breaks);
    if (changed) view.dispatch(view.state.tr.setMeta(layoutKey, { breaks: res.breaks }).setMeta("addToHistory", false));
    place(res);
    last = res;
    // Floating pictures placed on their pages: when one changes shape, the text flows again
    const moved = layoutImages(view, { pages: res.pages, pr: host.pages.getBoundingClientRect(), scale: scaleNow() });
    const out = changed || moved ? 0 : outsideLines(res);
    if (out) {
      if (rounds < 3) {
        log.warn(`layout check: ${out} line(s) outside the text area, laying out again`);
        rounds += 1;
        last = { pages: [], breaks: [], total: 0 };
        schedule(true);
        notify();
        return;
      }
      log.warn(`layout check: ${out} line(s) still outside the text area (${res.pages.length} pages, ${res.breaks.length} breaks, gaps in the text ${view.dom.querySelectorAll(".pm-gap").length})`);
    }
    // A new set of gaps changes the measurements a little: check again (a few times at most)
    if ((changed || moved) && rounds < 5) {
      rounds += 1;
      schedule(true);
    } else rounds = 0;
    notify();
  } catch (e) {
    log.error(`layout failed: ${e?.stack ?? e}`);
  } finally {
    running = false;
  }
}

/** Lines of text that are not inside the text area of a page (should be none). Only text
 *  counts: a table cell or a paragraph divided across pages is legitimately on two. */
function outsideLines(res) {
  const pr = host.pages.getBoundingClientRect();
  const sc = scaleNow();
  let n = 0;
  const walker = document.createTreeWalker(view.dom, NodeFilter.SHOW_TEXT);
  const range = document.createRange();
  for (let t = walker.nextNode(); t; t = walker.nextNode()) {
    if (!t.data.trim() || t.parentElement?.closest(".pm-gap, .pm-pbreak, .pm-sectbreak, .pm-hidden")) continue;
    range.selectNodeContents(t);
    for (const b of range.getClientRects()) {
      if (b.height < 1 || b.width < 1) continue;
      const top = (b.top - pr.top) / sc;
      const bot = (b.bottom - pr.top) / sc;
      if (!res.pages.some((p) => !p.blank && top >= p.top + p.topEff - 3 && bot <= p.top + p.g.ph - p.bottomEff + 3)) n++;
    }
  }
  return n;
}

/** Sheet positions, gap heights, headers and footers. */
function place(res) {
  const doc = view.state.doc;
  const hz = horizontal(doc);
  let y = PAD;
  for (const p of res.pages) {
    p.top = y;
    y += p.g.ph + GAP;
  }
  res.total = y - GAP + PAD;
  const first = res.pages.find((p) => !p.blank) ?? res.pages[0];
  const rootTop = first.top + first.topEff;
  host.pages.style.width = `${hz.maxW}px`;
  host.pages.style.height = `${res.total}px`;
  host.mount.style.paddingTop = `${rootTop}px`;
  // Gap heights: each continuation starts on the top margin of its page (below the repeated
  // header rows of a table). The gaps are still at zero height here: positions are natural.
  const rr = view.dom.getBoundingClientRect();
  const scale = scaleNow();
  const natTop = (el) => rootTop + (el.getBoundingClientRect().top - rr.top) / scale;
  const rules = [];
  let delta = 0; // how far everything below has moved
  // Breaks inside the cells of one row: each cell moves on its own, the row by its longest cell
  let group = null;
  const contentBottom = (td) => {
    const range = document.createRange();
    range.selectNodeContents(td);
    const r = range.getBoundingClientRect();
    return (r.bottom - rr.top) / scale;
  };
  const finish = () => {
    if (!group) return;
    let nat = -Infinity;
    let act = -Infinity;
    for (const td of group.row?.children ?? []) {
      if (td.tagName !== "TD") continue;
      const cb = contentBottom(td);
      nat = Math.max(nat, cb);
      act = Math.max(act, cb + (group.shift.get(td) ?? 0));
    }
    delta = group.base + (Number.isFinite(act - nat) ? act - nat : 0);
    group = null;
  };
  for (const el of view.dom.querySelectorAll(".pm-gap")) {
    const k = Number(el.dataset.gap);
    const b = res.breaks[k];
    if (!b) continue;
    const p = res.pages[b.page];
    // (a gap's own 1px of padding is part of the room it makes, see editor.css)
    const target = p.top + p.topEff + (b.headH || 0) - (el.tagName === "TR" ? 0 : 1);
    let h;
    if (b.inCell) {
      const td = el.closest("td");
      const row = td?.parentElement ?? null;
      if (!group || group.row !== row) {
        finish();
        group = { row, base: delta, shift: new Map() };
      }
      const own = group.shift.get(td) ?? 0;
      h = Math.max(0, target - (natTop(el) + group.base + own));
      group.shift.set(td, own + h);
    } else {
      finish();
      h = Math.max(0, target - (natTop(el) + delta));
      delta += h;
    }
    rules.push(`.pm-gap[data-gap="${k}"]{height:${h.toFixed(2)}px}`);
  }
  finish();
  gapStyle.textContent = rules.join("\n");
  cutRows(res, scale);
  headerClones(res, scale);
  drawNotes(res, scale);
  drawSheets(res, doc);
  sizeFrame();
  // Page fields in the text show the page they are on
  const pr = host.pages.getBoundingClientRect();
  for (const f of view.dom.querySelectorAll(".pm-field")) {
    const y = (f.getBoundingClientRect().top - pr.top) / scale;
    let k = 0;
    res.pages.forEach((p, i) => {
      if (y >= p.top) k = i;
    });
    fillField(f, res.pages[k], res.pages.length);
  }
}

/** The header rows of a table, repeated on the overlay at the top of each page it goes on to. */
function headerClones(res, scale) {
  const pr = host.pages.getBoundingClientRect();
  for (const b of res.breaks) {
    if (b.headOf === null || b.headOf === undefined || !b.headRows) continue;
    const tdom = view.nodeDOM(b.headOf);
    if (!(tdom instanceof HTMLElement)) continue;
    const p = res.pages[b.page];
    const clone = document.createElement("table");
    clone.className = `${tdom.className} pm-head-clone`;
    clone.style.cssText = tdom.style.cssText;
    clone.style.margin = "0";
    const cols = tdom.querySelector(":scope > colgroup");
    if (cols) clone.append(cols.cloneNode(true));
    const body = document.createElement("tbody");
    const rows = [...tdom.querySelectorAll(":scope > tbody > tr")].filter((x) => !x.classList.contains("pm-gap")).slice(0, b.headRows);
    for (const r of rows) body.append(r.cloneNode(true));
    clone.append(body);
    const wrap = document.createElement("div");
    wrap.className = "pm-head scribe-text";
    wrap.setAttribute("style", view.dom.getAttribute("style") ?? "");
    Object.assign(wrap.style, { position: "absolute", left: `${(tdom.getBoundingClientRect().left - pr.left) / scale}px`, top: `${p.top + p.topEff}px`, width: "auto", padding: "0", margin: "0", minHeight: "0" });
    wrap.append(clone);
    host.overlay.append(wrap);
  }
}

let cutStyle = null;
/**
 * Rows divided across pages: between the end of the row on one page and the top of the text
 * on the next, their cells are hidden (a mask: shading would show in the margins) and their
 * vertical borders are drawn piece by piece on the overlay, with a bottom border where the
 * row stops and a top border where it goes on (as in Word).
 */
function cutRows(res, scale) {
  if (!cutStyle) {
    cutStyle = document.createElement("style");
    cutStyle.id = "scribe-cuts";
    document.head.append(cutStyle);
  }
  host.overlay.replaceChildren();
  cutStyle.textContent = ""; // the borders measured with their colours
  const pr = host.pages.getBoundingClientRect();
  const Y = (y) => (y - pr.top) / scale;
  const X = (x) => (x - pr.left) / scale;
  const groups = new Map(); // `${cut}|${page}` → {cut, page, gaps}
  for (const el of view.dom.querySelectorAll(".pm-gap")) {
    const b = res.breaks[Number(el.dataset.gap)];
    if (!b?.inCell || b.cut === undefined) continue;
    const key = `${b.cut}|${b.page}`;
    if (!groups.has(key)) groups.set(key, { cut: b.cut, page: b.page, gaps: [], headH: b.headRows ? b.headH || 0 : 0 });
    groups.get(key).gaps.push(el);
  }
  const rows = new Map(); // cut → {tds, bands: [[start, end, headH]]}
  for (const g of groups.values()) {
    const tds = [...view.dom.querySelectorAll(`td[data-cut="${g.cut}"]`)];
    if (!tds.length) continue;
    const p = res.pages[g.page];
    const prev = res.pages[g.page - 1];
    const end = p.top + p.topEff;
    let start = Math.max(...g.gaps.map((el) => Y(el.getBoundingClientRect().top)));
    // Cells that end on the previous page lower than where the others stop
    for (const td of tds) {
      if (g.gaps.some((el) => td.contains(el))) continue;
      const range = document.createRange();
      range.selectNodeContents(td);
      const bottom = Y(range.getBoundingClientRect().bottom);
      if (prev && bottom > prev.top && bottom < end) start = Math.max(start, bottom);
    }
    start += parseFloat(getComputedStyle(tds[0]).paddingBottom) || 0;
    if (!rows.has(g.cut)) rows.set(g.cut, { tds, bands: [] });
    rows.get(g.cut).bands.push([start, end, g.headH]);
  }
  const rules = [];
  const line = (x, y, w, h, border, side) => {
    if (!border || / none|hidden/.test(` ${border}`) || border.startsWith("0px")) return;
    const d = document.createElement("div");
    d.className = "pm-cut-line";
    Object.assign(d.style, { left: `${x}px`, top: `${y}px`, width: `${Math.max(0, w)}px`, height: `${Math.max(0, h)}px`, [side]: border });
    host.overlay.append(d);
  };
  for (const [cut, v] of rows) {
    const r0 = v.tds[0].getBoundingClientRect();
    const top = Y(r0.top);
    const bottom = Y(r0.bottom);
    v.bands.sort((a, b) => a[0] - b[0]);
    // The pieces of the row, page by page
    const pieces = [];
    let from = top;
    for (const [a, b, headH] of v.bands) {
      pieces.push([from, a]);
      from = b + headH;
    }
    pieces.push([from, bottom]);
    for (const td of v.tds) {
      const r = td.getBoundingClientRect();
      const cs = getComputedStyle(td);
      const lw = parseFloat(cs.borderLeftWidth) || 0;
      const rw = parseFloat(cs.borderRightWidth) || 0;
      for (const [a, b] of pieces) {
        line(X(r.left) - lw / 2, a, 0, b - a, `${cs.borderLeftWidth} ${cs.borderLeftStyle} ${cs.borderLeftColor}`, "borderLeft");
        line(X(r.right) - rw / 2, a, 0, b - a, `${cs.borderRightWidth} ${cs.borderRightStyle} ${cs.borderRightColor}`, "borderRight");
      }
      // The row's bottom border where each piece stops, its top border where it goes on
      for (const [a, b, headH] of v.bands) {
        line(X(r.left), a - 1, r.width / scale, 0, `${cs.borderBottomWidth} ${cs.borderBottomStyle} ${cs.borderBottomColor}`, "borderTop");
        if (!headH) line(X(r.left), b, r.width / scale, 0, `${cs.borderTopWidth} ${cs.borderTopStyle} ${cs.borderTopColor}`, "borderTop");
      }
    }
    // (the repeated header rows, inside the first cell's gap, stay visible below the band)
    const stops = v.bands.map(([a, b]) => `#000 ${(a - top).toFixed(1)}px,transparent ${(a - top).toFixed(1)}px,transparent ${(b - top).toFixed(1)}px,#000 ${(b - top).toFixed(1)}px`).join(",");
    const mask = `linear-gradient(to bottom,#000 0,${stops},#000 100%)`;
    rules.push(`.scribe-text td[data-cut="${cut}"]{-webkit-mask-image:${mask};mask-image:${mask};border-left-color:transparent !important;border-right-color:transparent !important}`);
  }
  cutStyle.textContent = rules.join("\n");
}

/** Gaps at zero height: the text measured as if there were no pages. */
const ZERO_GAPS = ".scribe-text .pm-gap{height:0 !important}";

function drawSheets(res, doc) {
  const sheets = host.sheets;
  const have = [...sheets.querySelectorAll(":scope > .sheet")];
  const total = res.pages.length;
  res.pages.forEach((p, k) => {
    let el = have[k];
    if (!el) {
      el = document.createElement("div");
      el.className = "sheet";
      el.innerHTML = '<div class="hf hdr"></div><div class="hf ftr"></div>';
      sheets.append(el);
    }
    Object.assign(el.style, { left: `${p.x}px`, top: `${p.top}px`, width: `${p.g.pw}px`, height: `${p.g.ph}px` });
    el.dataset.page = String(k);
    el.classList.toggle("blank", p.blank);
    const tw = p.g.pw - p.g.left - p.g.right;
    for (const [cls, id, edge] of [["hdr", p.hdr, p.g.header], ["ftr", p.ftr, p.g.footer]]) {
      const box = el.querySelector(`.${cls}`);
      if (box.classList.contains("editing")) continue;
      const sig = `${p.blank ? "" : id}|${p.number}|${total}|${p.sectionPages}|${tw}|${hfVersion.get(doc.attrs.hf) ?? 0}|${doc.attrs.styles?.length ?? 0}`;
      Object.assign(box.style, { left: `${p.g.left}px`, width: `${tw}px`, [cls === "hdr" ? "top" : "bottom"]: `${edge}px`, [cls === "hdr" ? "bottom" : "top"]: "" });
      if (box.dataset.sig === sig) continue;
      box.dataset.sig = sig;
      box.dataset.id = id ?? "";
      box.replaceChildren();
      if (p.blank || !id) continue;
      const inner = hfElement(doc, id, tw);
      fillFields(inner, p, total);
      box.append(inner);
      if (inner.querySelector('.pm-img:not([data-wrap="inline"])')) placeStaticImages(inner, p, el.getBoundingClientRect(), scaleNow());
    }
  });
  for (const el of have.slice(res.pages.length)) el.remove();
}

/* ---------- the view ---------- */

/** Sets up the desk: the sheets layer behind the text and the gap style sheet. */
export function initLayout(desk, pages, sheets, mount) {
  // A frame of the zoomed size holds the pages (scaled with a transform: the browser then
  // reports every position in the same, scaled coordinates)
  const frame = document.createElement("div");
  frame.className = "pages-frame";
  pages.before(frame);
  frame.append(pages);
  // Lines drawn over the text (borders of table rows divided across pages)
  const overlay = document.createElement("div");
  overlay.className = "pm-overlay";
  pages.append(overlay);
  host = { desk, pages, sheets, mount, frame, overlay };
  gapStyle = document.createElement("style");
  gapStyle.id = "scribe-gaps";
  document.head.append(gapStyle);
  // Fonts that arrive late change the text's size
  document.fonts?.ready?.then(() => schedule(true));
  document.fonts?.addEventListener?.("loadingdone", () => schedule());
  desk.addEventListener(
    "wheel",
    (e) => {
      if (!e.ctrlKey) return;
      e.preventDefault();
      setZoom(Math.round(zoom * 100 + (e.deltaY < 0 ? 10 : -10)));
    },
    { passive: false },
  );
  // A double click on the top or bottom margin of a page edits its header or footer
  pages.addEventListener(
    "mousedown",
    (e) => {
      if (e.detail !== 2 || e.button !== 0 || pages.classList.contains("hf-editing")) return;
      const zone = zoneAt(e.clientX, e.clientY);
      if (!zone || zone.where === "body") return;
      e.preventDefault();
      e.stopPropagation();
      hfOpener?.(zone.page, zone.where);
    },
    true,
  );
}

let hfOpener = null;
/** What double-clicking a header or footer does (hf.js). */
export const onHeaderFooter = (fn) => (hfOpener = fn);

/** Which page and which part of it (header, body, footer) a screen point is on. */
export function zoneAt(x, y) {
  if (mode !== "print" || !last.pages.length) return null;
  const r = host.pages.getBoundingClientRect();
  const sc = r.width / (parseFloat(host.pages.style.width) || r.width);
  const py = (y - r.top) / sc;
  const page = last.pages.findIndex((p) => py >= p.top && py <= p.top + p.g.ph);
  if (page < 0) return null;
  const p = last.pages[page];
  const where = py < p.top + p.topEff ? "header" : py > p.top + p.g.ph - p.bottomEff ? "footer" : "body";
  return { page, where };
}

export const getMode = () => mode;
export function setMode(m) {
  if (m === mode) return;
  mode = m;
  log.info(`view: ${m === "draft" ? "Draft" : "Print Layout"}`);
  // The root's attributes depend on the mode: a transaction refreshes them
  if (view) view.dispatch(view.state.tr.setMeta(layoutKey, { breaks: m === "print" ? last.breaks : [] }).setMeta("addToHistory", false));
  last = { pages: [], breaks: [], total: 0 };
  schedule(true);
}

export const getZoom = () => zoom;
export function setZoom(percent) {
  const p = Math.max(10, Math.min(500, Math.round(percent)));
  zoom = p / 100;
  sizeFrame();
  log.debug(`zoom ${p}%`);
  schedule(true);
  notify();
}
/** Zoom so that the page width, or the whole page, fits the window. */
export function fitZoom(kind) {
  const doc = view.state.doc;
  const g = geometry(sectionsOf(doc)[0].sect);
  const w = host.desk.clientWidth - 40;
  const h = host.desk.clientHeight - 2 * PAD;
  const z = kind === "page" ? Math.min(w / horizontal(doc).maxW, h / g.ph) : w / horizontal(doc).maxW;
  setZoom(Math.floor(z * 100));
}

/** The last layout's pages: [{number, top, g, topEff, bottomEff, hdr, ftr, s, …}]. */
export const pagesNow = () => last.pages;

/** Physical page (index) of a document position. */
export function pageOfPos(pos) {
  if (mode !== "print" || !last.pages.length || !view) return 0;
  try {
    const c = view.coordsAtPos(pos);
    const r = host.pages.getBoundingClientRect();
    const sc = r.width / (parseFloat(host.pages.style.width) || r.width);
    const y = (c.top - r.top) / sc;
    let k = 0;
    last.pages.forEach((p, i) => {
      if (y >= p.top - GAP / 2) k = i;
    });
    return k;
  } catch {
    return 0;
  }
}

/** Scrolls the desk to a page (index). */
export function showPage(k) {
  const p = last.pages[k];
  if (!p) return;
  const r = host.pages.getBoundingClientRect();
  const sc = r.width / (parseFloat(host.pages.style.width) || r.width);
  host.desk.scrollTop += r.top + p.top * sc - host.desk.getBoundingClientRect().top - 8;
}

/**
 * Scrolls the desk so that document position `pos` is in view (a third from the top) when it
 * is not already: the editor's own scrolling does not know the desk. Returns the change.
 */
export function revealPos(pos) {
  if (!view || !host) return 0;
  try {
    const c = view.coordsAtPos(pos);
    const d = host.desk.getBoundingClientRect();
    if (c.top >= d.top + 8 && c.bottom <= d.bottom - 8) return 0;
    const before = host.desk.scrollTop;
    host.desk.scrollTop += c.top - d.top - d.height / 3;
    return host.desk.scrollTop - before;
  } catch {
    return 0;
  }
}

/**
 * Shows document position `pos` and keeps it shown for a moment. In WebKitGTK the view came
 * back to where it was right after following a link (7h test 4), although the desk had been
 * scrolled and nothing in the editor scrolls it back. For a second this watches the desk:
 * if it is pulled away while the cursor is still at `pos` it is put back (twice at most), and
 * each pull is logged with the selection and the focus, so the cause can be read in the log.
 * Scrolling by the user (wheel, keys, scroll bar) ends the watch. Returns the first scroll.
 */
export function holdPos(pos, label) {
  if (!view || !host) return 0;
  const desk = host.desk;
  const moved = revealPos(pos);
  const want = desk.scrollTop;
  const t0 = performance.now();
  let puts = 0;
  let done = false;
  const stop = () => {
    if (done) return;
    done = true;
    desk.removeEventListener("scroll", onScroll);
    for (const ev of ["wheel", "keydown", "pointerdown"]) desk.removeEventListener(ev, stop, true);
  };
  const domPos = () => {
    const s = document.getSelection();
    if (!s?.anchorNode || !view.dom.contains(s.anchorNode)) return "outside the text";
    try {
      return String(view.posAtDOM(s.anchorNode, s.anchorOffset));
    } catch {
      return "unknown";
    }
  };
  function onScroll() {
    const now = desk.scrollTop;
    if (Math.abs(now - want) < 2) return;
    const sel = view.state.selection.from;
    const focus = document.activeElement === view.dom ? "editor" : document.activeElement?.tagName.toLowerCase() || "none";
    log.info(`${label}: view pulled from ${Math.round(want)} to ${Math.round(now)} px after ${Math.round(performance.now() - t0)} ms (selection ${sel}, DOM selection ${domPos()}, focus ${focus})`);
    if (sel === pos && puts < 2) {
      puts += 1;
      desk.scrollTop = want;
    }
  }
  desk.addEventListener("scroll", onScroll);
  for (const ev of ["wheel", "keydown", "pointerdown"]) desk.addEventListener(ev, stop, true);
  setTimeout(() => {
    if (!done) log.debug(`${label}: view at ${Math.round(desk.scrollTop)} px after 1 s (wanted ${Math.round(want)}, put back ${puts} time(s))`);
    stop();
  }, 1000);
  return moved;
}

export const onLayout = (fn) => listeners.push(fn);
let once = [];
/** Runs `fn` once, after the next layout. */
export const afterLayout = (fn) => once.push(fn);
function notify() {
  for (const fn of listeners) fn(last);
  if (rounds === 0 && once.length) {
    const run = once;
    once = [];
    for (const fn of run) fn(last);
  }
}

/** Forgets measured header and footer heights (their content or the styles changed). */
export function headersChanged() {
  hfHeights.clear();
  hfVersion = new WeakMap();
  for (const b of host?.sheets.querySelectorAll(".hf") ?? []) b.dataset.sig = "";
  schedule(true);
}

/** The last layout's breaks (diagnostics and tests). */
export const breaksNow = () => last.breaks;
