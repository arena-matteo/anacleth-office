// Anacleth Scribe: tables of contents (stage 7h, PAG-REF-002).
//
// The table's paragraphs are ordinary paragraphs with a `toc` attribute {id, instr, sdt,
// title} (see files/docx_toc.rs); a frame and an "Update Table" button are drawn around them.
// An entry is a TOC n paragraph: the heading's text and a PAGEREF field, linked to a hidden
// bookmark (_Toc…) on the heading; a right tab with a leader before the page number.
// Page numbers are worked out once the pages are laid out (and again on Update Table).
import { Plugin, PluginKey, TextSelection } from "../../vendor/prosemirror-state/index.js";
import { Decoration, DecorationSet } from "../../vendor/prosemirror-view/index.js";
import { t } from "../i18n.js";
import { logger } from "../log.js";
import { ensureBookmark } from "./links.js";
import { allStyles, ensureStyle } from "./styles.js";

const log = logger("scribe-toc");
const key = new PluginKey("toc");

let viewOf = () => null;
let ctx = { outlineOf: () => null, textWidth: () => 9638, afterLayout: (fn) => fn(), pageOfPos: () => 0, pageLabel: (k) => String(k + 1), notice: () => {}, onUpdateClick: () => {} };
export function setTocContext(getView, c) {
  viewOf = getView;
  ctx = { ...ctx, ...c };
}

/* ---------- finding tables ---------- */

/** The tables of contents: [{id, from, to, paras: [{pos, node}], attrs}] (top level). */
export function tocsOf(doc) {
  const out = [];
  doc.forEach((node, pos) => {
    const toc = node.type.name === "paragraph" ? node.attrs.toc : null;
    if (!toc?.id) return;
    let cur = out[out.length - 1];
    if (!cur || cur.id !== toc.id || cur.to !== pos) {
      cur = { id: toc.id, from: pos, to: pos, paras: [], attrs: toc };
      out.push(cur);
    }
    cur.paras.push({ pos, node });
    cur.to = pos + node.nodeSize;
  });
  return out;
}

/** The table of contents the cursor is in (or the first one), or null. */
export function tocAt(state, anyOne = false) {
  const all = tocsOf(state.doc);
  const pos = state.selection.from;
  return all.find((x) => pos >= x.from && pos <= x.to) ?? (anyOne ? all[0] ?? null : null);
}

/** Options of a TOC instruction: levels \o "1-3", \h links, \n no page numbers, \p separator. */
export function optionsOf(instr = "") {
  const lv = /\\o\s+"(\d)-(\d)"/.exec(instr);
  return { from: lv ? Number(lv[1]) : 1, to: lv ? Number(lv[2]) : 3, links: /\\h/.test(instr), pages: !/\\n/.test(instr), uOutline: /\\u/.test(instr) };
}

export function instrOf(o) {
  return `TOC \\o "${o.from}-${o.to}"${o.links ? " \\h" : ""} \\z \\u${o.pages ? "" : " \\n"}`;
}

/* ---------- making the entries ---------- */

function styleId(tr, name) {
  const ref = allStyles(tr.doc).find((s) => s.name.toLowerCase() === name);
  if (!ref) return null;
  const e = ensureStyle(tr.doc, ref);
  if (e.styles) tr.setDocAttribute("styles", e.styles);
  return e.id;
}

/** Headings to list: [{pos, level (0-based), text}] outside any table of contents. */
function headings(doc, o) {
  const out = [];
  doc.descendants((node, pos) => {
    if (node.type.name !== "paragraph") return true;
    if (node.attrs.toc) return false;
    const lvl = ctx.outlineOf(node);
    if (lvl !== null && lvl >= o.from - 1 && lvl <= o.to - 1) {
      const text = textOf(node);
      if (text) out.push({ pos, level: lvl, text });
    }
    return false;
  });
  return out;
}

/** A heading's text for the table: its characters, without objects or tabs. */
function textOf(node) {
  let s = "";
  node.forEach((c) => {
    if (c.isText) s += c.text;
  });
  return s.replace(/\t/g, " ").replace(/\s+/g, " ").trim();
}

/**
 * The paragraphs of a table built in `tr`: bookmarks on the headings, entries with
 * links and page fields. `toc`: the attributes for every paragraph ({id, instr, sdt}).
 */
function buildParagraphs(tr, toc, o, leader, title) {
  const schema = tr.doc.type.schema;
  const list = headings(tr.doc, o);
  // Bookmarks: from the last heading back, so earlier positions stay right
  const names = new Array(list.length);
  for (let i = list.length - 1; i >= 0; i--) names[i] = ensureBookmark(tr, list[i].pos, "_Toc");
  const paras = [];
  if (title) {
    const sid = styleId(tr, "toc heading");
    paras.push(schema.nodes.paragraph.create({ style: sid, toc: { ...toc, title: true } }, schema.text(title)));
  }
  const width = ctx.textWidth();
  list.forEach((h, i) => {
    const sid = styleId(tr, `toc ${h.level + 1}`);
    const link = o.links ? [schema.marks.link.create({ href: `#${names[i]}`, xml: null, tooltip: null })] : [];
    const content = [schema.text(h.text, link)];
    if (o.pages) {
      content.push(schema.text("\t", link));
      content.push(schema.nodes.field.create({ instr: ` PAGEREF ${names[i]} \\h `, result: "1", lock: false }, null, link));
    }
    // (tab stops are measured from the margin, as in Word)
    const tabs = o.pages ? [{ pos: Math.max(1000, width), val: "right", leader }] : null;
    paras.push(schema.nodes.paragraph.create({ style: sid, tabs, toc: { ...toc, title: false } }, content));
  });
  if (!list.length) paras.push(schema.nodes.paragraph.create({ toc: { ...toc, title: false } }, schema.text(t("scribe.toc.noEntries"))));
  return paras;
}

/** Page numbers of the table's entries (their PAGEREF fields), once the pages are known. */
export function refreshPages(id, view = viewOf()) {
  const st = view.state;
  const toc = tocsOf(st.doc).find((x) => x.id === id);
  if (!toc) return;
  const marks = new Map();
  st.doc.descendants((n, pos) => {
    if (n.type.name === "opaque" && n.attrs.kind === "bookmark" && n.attrs.xml.includes("bookmarkStart")) {
      const name = /w:name="([^"]*)"/.exec(n.attrs.xml)?.[1];
      if (name) marks.set(name, pos);
    }
  });
  const tr = st.tr;
  st.doc.nodesBetween(toc.from, toc.to, (n, pos) => {
    if (n.type.name !== "field") return;
    const m = /PAGEREF\s+(\S+)/.exec(n.attrs.instr);
    const at = m ? marks.get(m[1]) : undefined;
    if (at === undefined) return;
    const label = ctx.pageLabel(ctx.pageOfPos(at));
    if (label !== n.attrs.result) tr.setNodeMarkup(pos, null, { ...n.attrs, result: label });
  });
  if (tr.docChanged) view.dispatch(tr.setMeta("addToHistory", false));
}

/** After the layout (twice: the table itself may move headings to other pages). */
function numberLater(id, view) {
  ctx.afterLayout(() => {
    refreshPages(id, view);
    ctx.afterLayout(() => refreshPages(id, view));
  });
}

const SDT = '<w:sdtPr><w:docPartObj><w:docPartGallery w:val="Table of Contents"/><w:docPartUnique/></w:docPartObj></w:sdtPr>';

/**
 * Inserts a table of contents at the cursor's paragraph (an empty paragraph is replaced).
 * `design`: "auto1" (title "Contents"), "auto2" (title "Table of Contents"), or "custom"
 * with options {from, to, links, pages, leader}.
 */
export function insertToc(design, opts = {}, view = viewOf()) {
  const st = view.state;
  const o = { from: 1, to: 3, links: true, pages: true, ...opts };
  const leader = opts.leader ?? "dot";
  const auto = design !== "custom";
  const toc = { id: `toc${Date.now() % 1e9}`, instr: instrOf(o), sdt: auto ? SDT : null, title: false };
  const title = auto ? t(design === "auto2" ? "scribe.toc.title2" : "scribe.toc.title1") : null;
  const tr = st.tr;
  // Where: the top-level block at the cursor (replaced when it is an empty paragraph)
  const $p = st.selection.$from;
  const top = $p.depth > 0 ? $p.before(1) : 0;
  const topNode = st.doc.nodeAt(top);
  const replace = topNode?.type.name === "paragraph" && topNode.content.size === 0 && !topNode.attrs.toc;
  const paras = buildParagraphs(tr, toc, o, leader, title);
  const where = tr.mapping.map(top);
  if (replace) tr.replaceWith(where, where + topNode.nodeSize, paras);
  else tr.insert(where, paras);
  tr.setSelection(TextSelection.near(tr.doc.resolve(where + 1)));
  view.dispatch(tr.scrollIntoView());
  view.focus();
  numberLater(toc.id, view);
  log.info(`table of contents inserted (${design}, levels ${o.from}-${o.to})`);
}

/** Update Table: page numbers only, or the whole table built again from the headings. */
export function updateToc(entire, view = viewOf(), id = null) {
  const st = view.state;
  const toc = id ? tocsOf(st.doc).find((x) => x.id === id) : tocAt(st, true);
  if (!toc) return ctx.notice(t("scribe.toc.none"));
  if (!entire) {
    refreshPages(toc.id, view);
    ctx.notice(t("scribe.toc.updatedPages"));
    return;
  }
  const o = optionsOf(toc.attrs.instr ?? "");
  // The leader and title as they are now
  const entry = toc.paras.find((p) => !p.node.attrs.toc.title && p.node.attrs.tabs?.length);
  const leader = entry?.node.attrs.tabs[0].leader ?? "dot";
  const titleP = toc.paras.find((p) => p.node.attrs.toc.title);
  const tr = st.tr;
  const paras = buildParagraphs(tr, { ...toc.attrs, title: false }, o, leader, null);
  const from = tr.mapping.map(toc.from);
  const to = tr.mapping.map(toc.to);
  // The title paragraph stays (with its text)
  const keep = titleP ? [titleP.node] : [];
  tr.replaceWith(from, to, [...keep, ...paras]);
  tr.setSelection(TextSelection.near(tr.doc.resolve(from + 1)));
  view.dispatch(tr);
  numberLater(toc.attrs.id, view);
  ctx.notice(t("scribe.toc.updated"));
}

/** Removes the table the cursor is in (or the first one). */
export function removeToc(view = viewOf()) {
  const toc = tocAt(view.state, true);
  if (!toc) return;
  const tr = view.state.tr.delete(toc.from, toc.to);
  if (!tr.doc.childCount) tr.insert(0, view.state.schema.nodes.paragraph.create());
  view.dispatch(tr);
  view.focus();
}

/* ---------- frame and button ---------- */

function decorations(state) {
  const doc = state.doc;
  const decos = [];
  const at = state.selection.from;
  for (const x of tocsOf(doc)) {
    const here = at >= x.from && at <= x.to;
    x.paras.forEach((p, i) => {
      const cls = ["pm-toc", i === 0 ? "pm-toc-first" : "", i === x.paras.length - 1 ? "pm-toc-last" : "", here ? "pm-toc-cur" : ""].filter(Boolean).join(" ");
      decos.push(Decoration.node(p.pos, p.pos + p.node.nodeSize, { class: cls }));
    });
    decos.push(
      Decoration.widget(
        x.from + 1,
        () => {
          const b = document.createElement("button");
          b.type = "button";
          b.className = "pm-toc-update";
          b.contentEditable = "false";
          b.textContent = `↻ ${t("scribe.toc.update")}…`;
          b.dataset.toc = x.id;
          b.addEventListener("mousedown", (e) => {
            e.preventDefault();
            e.stopPropagation();
            ctx.onUpdateClick(x.id);
          });
          return b;
        },
        { side: -1, key: `tocbtn-${x.id}`, ignoreSelection: true, stopEvent: () => true },
      ),
    );
  }
  return DecorationSet.create(doc, decos);
}

export function tocPlugin() {
  return new Plugin({
    key,
    state: {
      init: (_c, state) => decorations(state),
      apply: (tr, set, _old, state) => (tr.docChanged || tr.selectionSet ? decorations(state) : set),
    },
    props: { decorations: (state) => key.getState(state) },
  });
}
