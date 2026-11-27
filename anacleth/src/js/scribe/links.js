// Anacleth Scribe: links and bookmarks (stage 7h, PAG-REF-008/009).
//
// A link is the `link` mark: `href` is an address (http, mailto…) or "#name", a place in the
// document (a bookmark). Ctrl+click follows it: an address goes to the system's default
// program (the core refuses anything but web and e-mail addresses), a place scrolls there.
// Typing a web or e-mail address followed by a space or Enter makes it a link.
//
// A bookmark is a pair of kept elements (opaque nodes of kind "bookmark") holding
// w:bookmarkStart (with the name) and w:bookmarkEnd with the same id.
import { Plugin, PluginKey, TextSelection } from "../../vendor/prosemirror-state/index.js";
import { t } from "../i18n.js";
import { logger } from "../log.js";
import { holdPos } from "./layout.js";
import { allStyles, ensureStyle } from "./styles.js";

const log = logger("scribe-links");
const key = new PluginKey("links");

let viewOf = () => null;
let notice = () => {};
export function setLinksView(fn, noticeFn) {
  viewOf = fn;
  if (noticeFn) notice = noticeFn;
}

/* ---------- links ---------- */

/** The Hyperlink character style (added to the document when needed), as a mark. */
function hyperlinkStyle(tr) {
  const ref = allStyles(tr.doc).find((st) => st.name.toLowerCase() === "hyperlink" && st.type === "character");
  if (!ref) return null;
  const e = ensureStyle(tr.doc, ref);
  if (e.styles) tr.setDocAttribute("styles", e.styles);
  return tr.doc.type.schema.marks.cstyle.create({ id: e.id });
}

/** The link around the cursor or the selection: {from, to, href, tooltip, mark} or null. */
export function linkAt(state) {
  const type = state.schema.marks.link;
  const { from, to, $from } = state.selection;
  const parent = $from.parent;
  if (!parent.inlineContent) return null;
  const start = $from.start();
  // The mark at the cursor (or the first character of the selection)
  let mark = null;
  parent.forEach((child, off) => {
    if (mark) return;
    const a = start + off;
    const b = a + child.nodeSize;
    const here = from === to ? a < from && b >= from : a <= from && b > from;
    if (here) mark = type.isInSet(child.marks);
  });
  if (!mark && from === to) {
    const after = $from.nodeAfter;
    mark = after ? type.isInSet(after.marks) : null;
  }
  if (!mark) return null;
  // Its extent: from the cursor, the neighbouring nodes with the same mark
  const nodes = [];
  parent.forEach((child, off) => nodes.push({ from: start + off, to: start + off + child.nodeSize, on: Boolean(mark.isInSet(child.marks)) }));
  const k = nodes.findIndex((n) => n.on && n.from <= from && n.to >= from);
  if (k < 0) return null;
  let i = k;
  while (i > 0 && nodes[i - 1].on) i--;
  let j = k;
  while (j < nodes.length - 1 && nodes[j + 1].on) j++;
  return { from: nodes[i].from, to: nodes[j].to, href: mark.attrs.href, tooltip: mark.attrs.tooltip, mark };
}

/**
 * Makes `text` (or the selection, when text is null) a link to `href`. Without a selection
 * and with text, the text is inserted. Editing a link: its whole extent is replaced.
 */
export function setLink({ href, text = null, tooltip = null }, view = viewOf()) {
  const state = view.state;
  const type = state.schema.marks.link;
  const mark = type.create({ href, xml: null, tooltip: tooltip || null });
  const cur = linkAt(state);
  let { from, to } = state.selection;
  if (cur && (from === to || (from >= cur.from && to <= cur.to))) {
    from = cur.from;
    to = cur.to;
  }
  const tr = state.tr;
  // New links look as Word makes them: the Hyperlink character style
  const look = cur ? null : hyperlinkStyle(tr);
  const old = from < to ? state.doc.textBetween(from, to, " ", "￼") : "";
  if (text !== null && text !== "" && text !== old) {
    const marks = (from < to ? state.doc.resolve(from + 1).marks() : state.selection.$from.marks()).filter((m) => m.type !== type);
    tr.replaceWith(from, to, state.schema.text(text, [...marks, mark]));
    to = from + text.length;
  } else if (from === to) {
    const shown = text || href.replace(/^mailto:/, "");
    tr.insertText(shown, from, to);
    to = from + shown.length;
    tr.removeMark(from, to, type).addMark(from, to, mark);
  } else {
    tr.removeMark(from, to, type).addMark(from, to, mark);
  }
  if (look) tr.addMark(from, to, look);
  tr.setSelection(TextSelection.create(tr.doc, to));
  view.dispatch(tr.scrollIntoView());
  view.focus();
  log.debug("link set");
}

/** Removes the link around the cursor (the text stays). */
export function removeLink(view = viewOf()) {
  const cur = linkAt(view.state);
  if (!cur) return false;
  view.dispatch(view.state.tr.removeMark(cur.from, cur.to, view.state.schema.marks.link));
  view.focus();
  return true;
}

/** The address of the link at a clicked position: the node clicked on (a field), else the
 * character after the position, else the one before it. */
export function linkHrefAt(doc, pos, inside = -1) {
  const type = doc.type.schema.marks.link;
  const $p = doc.resolve(pos);
  const atom = inside >= 0 ? doc.nodeAt(inside) : null;
  for (const n of [atom?.isInline ? atom : null, $p.nodeAfter, $p.nodeBefore]) {
    const m = n && type.isInSet(n.marks);
    if (m?.attrs.href) return m.attrs.href;
  }
  return null;
}

/** Follows a link: an address to the system, "#name" to the bookmark or heading. */
export async function followLink(href, view = viewOf()) {
  if (!href) return;
  if (href.startsWith("#")) {
    const name = decodeURIComponent(href.slice(1));
    if (name === "_top") {
      view.dispatch(view.state.tr.setSelection(TextSelection.atStart(view.state.doc)).scrollIntoView());
      view.focus();
      return;
    }
    const b = bookmarksOf(view.state.doc).find((x) => x.name === name);
    if (b) {
      const t0 = performance.now();
      view.dispatch(view.state.tr.setSelection(TextSelection.near(view.state.doc.resolve(b.from))).scrollIntoView());
      view.focus();
      const at = view.state.selection.from;
      requestAnimationFrame(() => {
        const moved = holdPos(at, `link to ${name}`);
        log.debug(`went to ${name} (position ${at}, scrolled ${Math.round(moved)} px, ${Math.round(performance.now() - t0)} ms)`);
      });
    } else {
      log.info(`link target ${name} not found`);
      notice(t("scribe.link.noTarget", { name }));
    }
    return;
  }
  let url = href.trim();
  if (/^www\./i.test(url)) url = `http://${url}`;
  try {
    await window.__TAURI__.core.invoke("scribe_open_link", { url });
    notice(t("scribe.link.opened", { url }));
  } catch (e) {
    notice(String(e).includes("UNSUPPORTED_LINK") ? t("scribe.link.unsupported", { url }) : t("scribe.link.failed"));
  }
}

/* ---------- automatic links ---------- */

const URL_END = /((?:https?:\/\/|ftp:\/\/|www\.)[^\s<>"]+|mailto:[^\s<>"]+|[\w.+-]+@[\w-]+(?:\.[\w-]+)+)$/i;

/** The address just typed before `pos` (a space, Enter or Tab ends it): {from, to, href}. */
function addressBefore(state, pos) {
  const $p = state.doc.resolve(pos);
  if (!$p.parent.inlineContent) return null;
  const start = $p.start();
  const text = state.doc.textBetween(start, pos, "￼", "￼");
  const m = URL_END.exec(text);
  if (!m) return null;
  let s = m[1].replace(/[.,;:!?)\]'"»]+$/, "");
  if (s.length < 5) return null;
  const from = pos - (text.length - m.index);
  const to = from + s.length;
  if (state.doc.rangeHasMark(from, to, state.schema.marks.link)) return null;
  const href = /^[\w.+-]+@/.test(s) ? `mailto:${s}` : /^www\./i.test(s) ? `http://${s}` : s;
  return { from, to, href };
}

function autoLink(view, pos) {
  const a = addressBefore(view.state, pos);
  if (!a) return;
  const mark = view.state.schema.marks.link.create({ href: a.href, xml: null, tooltip: null });
  const tr = view.state.tr.addMark(a.from, a.to, mark);
  const look = hyperlinkStyle(tr);
  if (look) tr.addMark(a.from, a.to, look);
  view.dispatch(tr.setMeta(key, "auto"));
  log.debug("address typed: made a link");
}

/* ---------- bookmarks ---------- */

const NAME = /w:name="([^"]*)"/;
const ID = /w:id="([^"]*)"/;
const unescapeXml = (s) => s.replace(/&quot;/g, '"').replace(/&apos;/g, "'").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&amp;/g, "&");
const escapeXml = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/** The document's bookmarks: [{name, id, from (start node), to (end node), hidden}]. */
export function bookmarksOf(doc) {
  const starts = new Map();
  const ends = new Map();
  doc.descendants((node, pos) => {
    if (node.type.name !== "opaque" || node.attrs.kind !== "bookmark") return;
    const xml = node.attrs.xml || "";
    const id = ID.exec(xml)?.[1];
    if (id === undefined) return;
    if (xml.includes("bookmarkStart")) starts.set(id, { pos, name: unescapeXml(NAME.exec(xml)?.[1] ?? "") });
    else if (xml.includes("bookmarkEnd")) ends.set(id, pos);
  });
  const out = [];
  for (const [id, s] of starts) out.push({ id, name: s.name, from: s.pos, to: ends.get(id) ?? s.pos, hidden: s.name.startsWith("_") });
  return out;
}

/** A name Word accepts: a letter first, then letters, digits or _ (40 at most). */
export const validBookmarkName = (n) => /^[\p{L}][\p{L}\p{N}_]{0,39}$/u.test(n);

function nextBookmarkId(doc) {
  let max = 0;
  doc.descendants((node) => {
    if (node.type.name === "opaque" && node.attrs.kind === "bookmark") {
      const id = Number(ID.exec(node.attrs.xml || "")?.[1]);
      if (Number.isFinite(id)) max = Math.max(max, id);
    }
  });
  return max + 1;
}

function bookmarkNodes(schema, id, name) {
  const op = schema.nodes.opaque;
  return [op.create({ xml: `<w:bookmarkStart w:id="${id}" w:name="${escapeXml(name)}"/>`, kind: "bookmark", text: "" }), op.create({ xml: `<w:bookmarkEnd w:id="${id}"/>`, kind: "bookmark", text: "" })];
}

/** Removes a bookmark (its two markers) from a transaction. */
function deleteIn(tr, b) {
  const positions = [b.from, b.to].filter((x, i, a) => a.indexOf(x) === i).sort((x, y) => y - x);
  for (const p of positions) {
    const n = tr.doc.nodeAt(p);
    if (n?.type.name === "opaque" && n.attrs.kind === "bookmark") tr.delete(p, p + 1);
  }
}

/** Adds a bookmark around the selection (a name already used moves there). */
export function addBookmark(name, view = viewOf()) {
  const state = view.state;
  const old = bookmarksOf(state.doc).find((b) => b.name.toLowerCase() === name.toLowerCase());
  const tr = state.tr;
  if (old) deleteIn(tr, old);
  const from = tr.mapping.map(state.selection.from, -1);
  const to = tr.mapping.map(state.selection.to, 1);
  const id = nextBookmarkId(tr.doc);
  const [s, e] = bookmarkNodes(state.schema, id, name);
  tr.insert(to, e);
  tr.insert(from, s);
  view.dispatch(tr);
  view.focus();
  log.info(`bookmark ${name} added`);
}

export function deleteBookmark(name, view = viewOf()) {
  const b = bookmarksOf(view.state.doc).find((x) => x.name === name);
  if (!b) return;
  const tr = view.state.tr;
  deleteIn(tr, b);
  view.dispatch(tr);
}

/** Selects a bookmark's text (or puts the cursor there). */
export function goToBookmark(name, view = viewOf()) {
  const b = bookmarksOf(view.state.doc).find((x) => x.name === name);
  if (!b) return;
  const doc = view.state.doc;
  const sel = b.to > b.from + 1 ? TextSelection.create(doc, Math.min(b.from + 1, doc.content.size), b.to) : TextSelection.near(doc.resolve(b.from + 1));
  view.dispatch(view.state.tr.setSelection(sel).scrollIntoView());
  view.focus();
}

/** Makes sure a paragraph (at `pos`) has a hidden bookmark around its text: its name. */
export function ensureBookmark(tr, pos, prefix) {
  const node = tr.doc.nodeAt(pos);
  if (!node) return null;
  let found = null;
  node.forEach((child) => {
    if (!found && child.type.name === "opaque" && child.attrs.kind === "bookmark" && child.attrs.xml.includes("bookmarkStart")) {
      const name = unescapeXml(NAME.exec(child.attrs.xml)?.[1] ?? "");
      if (name.startsWith(prefix)) found = name;
    }
  });
  if (found) return found;
  const name = `${prefix}${String(Date.now() % 1e9).padStart(9, "0")}${Math.floor(Math.random() * 90 + 10)}`;
  const id = nextBookmarkId(tr.doc);
  const [s, e] = bookmarkNodes(tr.doc.type.schema, id, name);
  tr.insert(pos + node.nodeSize - 1, e);
  tr.insert(pos + 1, s);
  return name;
}

/* ---------- the plugin ---------- */

export function linksPlugin() {
  return new Plugin({
    key,
    // Diagnosis of 7h test 4: every Ctrl+press in the window, before anything can stop it,
    // so the log shows whether a lost Ctrl+click ever reached the editor
    view() {
      const spy = (e) => {
        if (e.button !== 0 || !(e.ctrlKey || e.metaKey)) return;
        const tgt = e.target?.nodeType === 1 ? e.target : e.target?.parentElement;
        // Where the press is against the boxes around it: the target, the paragraph above it
        // and what a fresh hit test finds at the same point (a stale target shows up here)
        const name = (n) => (n ? `${n.tagName.toLowerCase()}.${String(n.className || "-").replace(/\s+/g, ".")}` : "none");
        const box = (n) => {
          const r = n?.getBoundingClientRect?.();
          return r ? `${Math.round(r.top)}–${Math.round(r.bottom)}` : "-";
        };
        const para = tgt?.closest?.("p, h1, h2, h3, h4, h5, h6, li");
        const desk = document.querySelector(".desk");
        log.debug(`ctrl+press in the window: clicks ${e.detail}, at y ${Math.round(e.clientY)}, on ${name(tgt)} ${box(tgt)}, paragraph above ${name(para?.previousElementSibling)} ${box(para?.previousElementSibling)}, hit test now ${name(document.elementFromPoint(e.clientX, e.clientY))}, desk scrolled ${Math.round(desk?.scrollTop ?? -1)} px`);
      };
      window.addEventListener("mousedown", spy, true);
      return { destroy: () => window.removeEventListener("mousedown", spy, true) };
    },
    props: {
      handleTextInput(view, from, _to, text) {
        if (/^[\s]$/.test(text)) autoLink(view, from);
        return false;
      },
      handleKeyDown(view, e) {
        if ((e.key === "Enter" || e.key === "Tab") && !e.ctrlKey && !e.altKey && view.state.selection.empty) autoLink(view, view.state.selection.from);
        return false;
      },
      // Ctrl+click: taken at the button press, so neither the browser nor the editor moves
      // the selection to the clicked spot (WebKit would put it back there after the jump);
      // the link is followed once the button is released. Any part of the link counts: its
      // text, a tab or a field (the page number of a table of contents entry).
      handleDOMEvents: {
        mousedown(view, e) {
          if (e.button !== 0 || !(e.ctrlKey || e.metaKey) || e.shiftKey || e.altKey) return false;
          const at = view.posAtCoords({ left: e.clientX, top: e.clientY });
          const href = at && linkHrefAt(view.state.doc, at.pos, at.inside);
          // 7h test 4: only the first Ctrl+click of a session was followed; say what each one hit
          const tgt = e.target?.nodeType === 1 ? e.target : e.target?.parentElement;
          log.debug(`ctrl+mousedown: clicks ${e.detail}, position ${at ? `${at.pos} (inside ${at.inside})` : "none"}, on ${tgt?.tagName.toLowerCase()}.${tgt?.className || "-"}, ${href ? "a link" : "no link"}`);
          if (!href) return false;
          e.preventDefault();
          const go = () => {
            window.removeEventListener("mouseup", go, true);
            log.info(`ctrl+click on a link to ${href.startsWith("#") ? href : "an address"}`);
            setTimeout(() => followLink(href, view), 0);
          };
          window.addEventListener("mouseup", go, true);
          return true;
        },
        click(_view, e) {
          if (e.target.closest?.("a.pm-link")) e.preventDefault();
          return false;
        },
        mouseover(_view, e) {
          const a = e.target.closest?.("a.pm-link");
          if (a && !a.dataset.tip) {
            a.dataset.tip = "1";
            const tip = a.getAttribute("data-tooltip");
            a.title = `${tip || a.getAttribute("href")}\n${t("scribe.link.ctrlClick")}`;
          }
          return false;
        },
      },
    },
  });
}
