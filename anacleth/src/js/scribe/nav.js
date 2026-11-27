// Anacleth Scribe: the Navigation pane (stage 7h, PAG-UI-006 and PAG-TXT-005). On the left of
// the pages: a search box (Ctrl+F) that highlights every match, and two tabs:
// - Headings: the outline (paragraphs with an outline level, from their style or their own
//   setting); a click goes there, the arrows fold a branch, dragging a heading moves its
//   whole section (the heading and everything up to the next heading of the same level);
// - Results: the matches in their context.
import { TextSelection } from "../../vendor/prosemirror-state/index.js";
import { t } from "../i18n.js";
import { logger } from "../log.js";
import { el } from "../sheetdlg.js";
import { effectiveParagraph } from "./lists.js";
import { clearFind, findNext, onResults, openFindWindow, refresh, search, selectMatch } from "./find.js";

const log = logger("scribe-nav");

let viewOf = () => null;
let pane = null;
const folded = new Set(); // heading texts+positions folded (by index of heading in the list)

/** Outline level 0–8 of a paragraph, or null (body text). */
export function outlineOf(doc, node) {
  if (node.type.name !== "paragraph") return null;
  const lvl = effectiveParagraph(doc, node.attrs).outline;
  return lvl === null || lvl === undefined || lvl > 8 ? null : lvl;
}

/** The document's headings: [{pos, level, text, top}] (top: a heading of the body, not in a table). */
export function headingsOf(doc) {
  const out = [];
  doc.descendants((node, pos, parent) => {
    if (node.type.name === "paragraph") {
      const level = outlineOf(doc, node);
      if (level !== null) out.push({ pos, level, text: node.textContent.trim() || t("scribe.nav.empty"), top: parent === doc });
      return false;
    }
    return true;
  });
  return out;
}

/** Where the section of heading `i` ends (the next heading of the same or a higher level). */
function sectionEnd(doc, list, i) {
  for (let k = i + 1; k < list.length; k++) if (list[k].top && list[k].level <= list[i].level) return list[k].pos;
  return doc.content.size;
}

/** Moves the section of heading `a` to position `to` (a heading's start, or a section's end). */
function moveSection(view, list, a, to) {
  const doc = view.state.doc;
  const h = list[a];
  if (!h.top) return;
  const end = sectionEnd(doc, list, a);
  if (to >= h.pos && to <= end) return; // into itself, or where it already is
  const slice = doc.slice(h.pos, end);
  const tr = view.state.tr.delete(h.pos, end);
  const at = tr.mapping.map(to, -1);
  tr.insert(at, slice.content);
  tr.setSelection(TextSelection.near(tr.doc.resolve(at + 1)));
  view.dispatch(tr.scrollIntoView());
  log.info("section moved");
}

function build() {
  const view = document.querySelector('.view[data-view="scribe"]');
  const close = el("button", { className: "sp-close", type: "button", title: t("btn.close"), textContent: "×" });
  close.addEventListener("click", () => toggleNav(false));
  const input = el("input", { type: "search", className: "nav-search", placeholder: t("scribe.nav.search") });
  const opts = el("button", { type: "button", className: "nav-opts", title: t("scribe.nav.more"), textContent: "▾" });
  const up = el("button", { type: "button", className: "nav-step", title: t("scribe.find.prev"), textContent: "▲" });
  const down = el("button", { type: "button", className: "nav-step", title: t("scribe.find.next"), textContent: "▼" });
  const count = el("div", { className: "nav-count" });
  const tabH = el("button", { type: "button", className: "fc-tab", textContent: t("scribe.nav.headings") });
  const tabR = el("button", { type: "button", className: "fc-tab", textContent: t("scribe.nav.results") });
  const list = el("div", { className: "nav-list" });
  const box = el(
    "aside",
    { className: "nav-pane", hidden: true },
    el("div", { className: "sp-head" }, el("span", { textContent: t("scribe.nav.title") }), close),
    el("div", { className: "nav-searchrow" }, input, opts),
    el("div", { className: "nav-countrow" }, count, up, down),
    el("div", { className: "fc-tabs nav-tabs" }, tabH, tabR),
    list,
  );
  view.prepend(box);
  pane = { box, input, count, list, tab: "headings", tabH, tabR, matches: [], current: -1 };
  const setTab = (k) => {
    pane.tab = k;
    tabH.setAttribute("aria-selected", String(k === "headings"));
    tabR.setAttribute("aria-selected", String(k === "results"));
    render();
  };
  tabH.addEventListener("click", () => setTab("headings"));
  tabR.addEventListener("click", () => setTab("results"));
  setTab("headings");
  input.addEventListener("input", () => {
    search.query = input.value;
    refresh();
    if (input.value && pane.tab !== "results") setTab("results");
    if (!input.value) setTab("headings");
  });
  input.addEventListener("keydown", (e) => {
    e.stopPropagation();
    if (e.key === "Enter") {
      e.preventDefault();
      search.query = input.value;
      findNext(e.shiftKey ? -1 : 1);
    } else if (e.key === "Escape") {
      e.preventDefault();
      input.value = "";
      search.query = "";
      clearFind();
      setTab("headings");
      viewOf()?.focus();
    }
  });
  up.addEventListener("click", () => findNext(-1));
  down.addEventListener("click", () => findNext(1));
  opts.addEventListener("click", () => openFindWindow("find"));
  onResults((ms, cur) => {
    pane.matches = ms;
    pane.current = cur;
    count.textContent = search.query ? (ms.length ? t("scribe.nav.resultOf", { i: cur + 1 || 1, n: ms.length }) : t("scribe.find.none")) : "";
    if (pane.tab === "results") render();
  });
}

function render() {
  if (!pane || pane.box.hidden) return;
  const view = viewOf();
  if (!view) return;
  const list = pane.list;
  list.replaceChildren();
  if (pane.tab === "results") {
    if (!pane.matches.length) {
      list.append(el("p", { className: "nav-empty", textContent: search.query ? t("scribe.find.none") : t("scribe.nav.typeToSearch") }));
      return;
    }
    pane.matches.slice(0, 500).forEach((m, i) => {
      const before = m.para.slice(Math.max(0, m.at - 30), m.at).replace(/￼/g, "");
      const hit = m.para.slice(m.at, m.at + (m.to - m.from));
      const after = m.para.slice(m.at + (m.to - m.from), m.at + (m.to - m.from) + 40).replace(/￼/g, "");
      const b = el("button", { type: "button", className: `nav-hit${i === pane.current ? " on" : ""}` }, el("span", { textContent: `${m.at > 30 ? "…" : ""}${before}` }), el("mark", { textContent: hit }), el("span", { textContent: after }));
      b.addEventListener("click", () => selectMatch(i));
      list.append(b);
    });
    return;
  }
  const heads = headingsOf(view.state.doc);
  if (!heads.length) {
    list.append(el("p", { className: "nav-empty", textContent: t("scribe.nav.noHeadings") }));
    return;
  }
  // The heading the cursor is in (its section)
  const from = view.state.selection.from;
  let here = -1;
  heads.forEach((h, i) => {
    if (h.pos <= from) here = i;
  });
  let hideBelow = null;
  heads.forEach((h, i) => {
    if (hideBelow !== null && h.level > hideBelow) return;
    hideBelow = null;
    const hasKids = heads[i + 1] && heads[i + 1].level > h.level;
    const key = `${i}|${h.text}`;
    const isFolded = folded.has(key);
    if (isFolded) hideBelow = h.level;
    const tw = el("button", { type: "button", className: "nav-twist", textContent: hasKids ? (isFolded ? "▸" : "▾") : "" });
    tw.tabIndex = -1;
    tw.addEventListener("click", (e) => {
      e.stopPropagation();
      if (!hasKids) return;
      isFolded ? folded.delete(key) : folded.add(key);
      render();
    });
    const row = el("div", { className: `nav-head${i === here ? " on" : ""}`, draggable: h.top }, tw, el("span", { className: "nav-text", textContent: h.text }));
    row.style.paddingLeft = `${4 + h.level * 14}px`;
    row.addEventListener("click", () => {
      const v = viewOf();
      v.dispatch(v.state.tr.setSelection(TextSelection.near(v.state.doc.resolve(h.pos + 1))).scrollIntoView());
      v.focus();
    });
    row.addEventListener("dragstart", (e) => {
      e.dataTransfer.setData("text/x-scribe-heading", String(i));
      e.dataTransfer.effectAllowed = "move";
    });
    // Dropped on the upper half: before this heading; on the lower half: after its section
    const below = (e) => e.clientY > row.getBoundingClientRect().top + row.getBoundingClientRect().height / 2;
    row.addEventListener("dragover", (e) => {
      if (![...e.dataTransfer.types].includes("text/x-scribe-heading")) return;
      e.preventDefault();
      row.classList.toggle("drop", !below(e));
      row.classList.toggle("drop-after", below(e));
    });
    row.addEventListener("dragleave", () => row.classList.remove("drop", "drop-after"));
    row.addEventListener("drop", (e) => {
      e.preventDefault();
      row.classList.remove("drop", "drop-after");
      const a = Number(e.dataTransfer.getData("text/x-scribe-heading"));
      if (!Number.isFinite(a) || a === i) return;
      const v = viewOf();
      moveSection(v, heads, a, below(e) ? sectionEnd(v.state.doc, heads, i) : h.pos);
    });
    list.append(row);
  });
  // Dropped below the last heading: the section goes to the end
  const tail = el("div", { className: "nav-tail" });
  tail.addEventListener("dragover", (e) => {
    if ([...e.dataTransfer.types].includes("text/x-scribe-heading")) e.preventDefault();
  });
  tail.addEventListener("drop", (e) => {
    e.preventDefault();
    const a = Number(e.dataTransfer.getData("text/x-scribe-heading"));
    if (Number.isFinite(a)) moveSection(viewOf(), heads, a, viewOf().state.doc.content.size);
  });
  list.append(tail);
}

export const navShown = () => Boolean(pane && !pane.box.hidden);

/** Shows or hides the pane (View › Navigation Pane); `searchFocus` for Ctrl+F. */
export function toggleNav(show = !navShown(), searchFocus = false) {
  if (!pane) build();
  pane.box.hidden = !show;
  if (show) {
    render();
    if (searchFocus) {
      const v = viewOf();
      const sel = v?.state.selection;
      if (sel && !sel.empty && sel.to - sel.from < 120) {
        const text = v.state.doc.textBetween(sel.from, sel.to, " ");
        if (!text.includes("\n")) {
          pane.input.value = text;
          search.query = text;
          refresh();
        }
      }
      pane.input.focus();
      pane.input.select();
    }
  } else {
    clearFind();
    viewOf()?.focus();
  }
  log.debug(`navigation pane ${show ? "shown" : "hidden"}`);
}

let timer = 0;
/** The pane follows the text (headings change, the cursor moves). */
export function initNav(getView, onChange) {
  viewOf = getView;
  onChange(() => {
    clearTimeout(timer);
    timer = setTimeout(() => pane?.tab === "headings" && render(), 200);
  });
}
