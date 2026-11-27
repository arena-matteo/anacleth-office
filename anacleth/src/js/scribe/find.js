// Anacleth Scribe: find, replace and go to (stage 7h, PAG-TXT-005).
//
// The search runs over the text of every paragraph (also in tables): pictures, fields and
// other objects count as one character that nothing matches. Options: match case, whole
// words, wildcards (the reference's operators: ? * @ [ ] [!] {n,m} < > ( ) and \n in the
// replacement). All matches are highlighted; the current one is selected. Replace All is one
// undo step. The Find and Replace window stays open while the text is edited (not modal).
import { Plugin, PluginKey, TextSelection, NodeSelection } from "../../vendor/prosemirror-state/index.js";
import { Decoration, DecorationSet } from "../../vendor/prosemirror-view/index.js";
import { t } from "../i18n.js";
import { logger } from "../log.js";
import { el } from "../sheetdlg.js";
import { undo, redo } from "../../vendor/prosemirror-history/index.js";

const log = logger("scribe-find");
const key = new PluginKey("find");
const OBJ = "￼";

let viewOf = () => null;
export function setFindView(fn) {
  viewOf = fn;
}

/* ---------- the search ---------- */

/** Options of the current search, shared by the pane and the window. */
export const search = { query: "", matchCase: false, wholeWord: false, wildcards: false };

const escapeRe = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** The reference's wildcard operators as a regular expression (null if unreadable). */
export function wildcardRegex(q) {
  let out = "";
  for (let i = 0; i < q.length; i++) {
    const c = q[i];
    if (c === "\\" && i + 1 < q.length) {
      out += escapeRe(q[++i]);
    } else if (c === "?") out += ".";
    else if (c === "*") out += "[^]*?";
    else if (c === "@") out += "+";
    else if (c === "<") out += "(?<![\\p{L}\\p{N}])(?=[\\p{L}\\p{N}])";
    else if (c === ">") out += "(?<=[\\p{L}\\p{N}])(?![\\p{L}\\p{N}])";
    else if (c === "[") {
      const end = q.indexOf("]", i + 1);
      if (end < 0) return null;
      let set = q.slice(i + 1, end);
      if (set.startsWith("!")) set = `^${set.slice(1)}`;
      out += `[${set.replace(/\\/g, "\\\\").replace(/\]/g, "\\]")}]`;
      i = end;
    } else if (c === "{") {
      const end = q.indexOf("}", i + 1);
      if (end < 0) return null;
      out += `{${q.slice(i + 1, end).replace(/;/g, ",")}}`;
      i = end;
    } else if (c === "(" || c === ")") out += c;
    else out += escapeRe(c);
  }
  return out;
}

/** The search and its options, for the log. */
const describe = () => `"${search.query}"${search.matchCase ? " case" : ""}${search.wholeWord ? " words" : ""}${search.wildcards ? " wildcards" : ""}`;

/** The search as a regular expression (null when there is nothing to look for). */
export function regexOf(o = search) {
  if (!o.query) return null;
  let src = o.wildcards ? wildcardRegex(o.query) : escapeRe(o.query).replace(/\\\^t|\^t/g, "\\t");
  if (src === null) return null;
  if (o.wholeWord && !o.wildcards) src = `(?<![\\p{L}\\p{N}_])${src}(?![\\p{L}\\p{N}_])`;
  try {
    return new RegExp(src, `gu${o.matchCase || o.wildcards ? "" : "i"}`);
  } catch {
    return null;
  }
}

/** Every match in the document: [{from, to, text}]. */
export function findAll(doc, re) {
  const out = [];
  if (!re) return out;
  doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    let text = "";
    node.forEach((child) => {
      text += child.isText ? child.text : OBJ.repeat(child.nodeSize);
    });
    re.lastIndex = 0;
    for (let m = re.exec(text); m; m = re.exec(text)) {
      if (!m[0].length) {
        re.lastIndex += 1;
        continue;
      }
      if (m[0].includes(OBJ)) continue;
      out.push({ from: pos + 1 + m.index, to: pos + 1 + m.index + m[0].length, groups: m.slice(1), para: text, at: m.index });
    }
    return false;
  });
  return out;
}

/* ---------- highlights ---------- */

function decorationsFor(doc, matches, current) {
  return DecorationSet.create(
    doc,
    matches.map((m, i) => Decoration.inline(m.from, m.to, { class: i === current ? "pm-find pm-find-cur" : "pm-find" })),
  );
}

export function findPlugin() {
  return new Plugin({
    key,
    state: {
      init: () => ({ matches: [], current: -1, on: false, deco: DecorationSet.empty }),
      apply(tr, st, _old, state) {
        const meta = tr.getMeta(key);
        if (meta) {
          const matches = meta.on ? findAll(state.doc, regexOf()) : [];
          const current = meta.current ?? -1;
          return { matches, current, on: meta.on, deco: decorationsFor(state.doc, matches, current) };
        }
        if (st.on && tr.docChanged) {
          const matches = findAll(state.doc, regexOf());
          const current = Math.min(st.current, matches.length - 1);
          return { matches, current, on: true, deco: decorationsFor(state.doc, matches, current) };
        }
        return st;
      },
    },
    props: { decorations: (state) => key.getState(state)?.deco },
  });
}

const listeners = new Set();
/** Called with (matches, current) whenever the search or its results change. */
export function onResults(fn) {
  listeners.add(fn);
}
function notify(view) {
  const st = key.getState(view.state);
  for (const fn of listeners) fn(st?.matches ?? [], st?.current ?? -1);
}

export const findState = (state) => key.getState(state);

let logTimer = 0;
/** Runs the search again (new text or options) and highlights every match. */
export function refresh(view = viewOf(), current = null) {
  if (!view) return [];
  const re = regexOf();
  const on = Boolean(re);
  let cur = current;
  if (cur === null && on) {
    // The first match at or after the cursor
    const all = findAll(view.state.doc, re);
    const from = view.state.selection.from;
    cur = all.findIndex((m) => m.from >= from);
    if (cur < 0) cur = all.length ? 0 : -1;
  }
  view.dispatch(view.state.tr.setMeta(key, { on, current: cur }).setMeta("addToHistory", false));
  notify(view);
  const found = key.getState(view.state).matches;
  clearTimeout(logTimer);
  if (search.query) logTimer = setTimeout(() => log.debug(`search ${describe()}: ${re ? found.length : "unreadable"}`), 800);
  return found;
}

/** Highlights off (the pane or the window closed). */
export function clearFind(view = viewOf()) {
  if (!view || !key.getState(view.state)?.on) return;
  view.dispatch(view.state.tr.setMeta(key, { on: false }).setMeta("addToHistory", false));
  notify(view);
}

/** Selects match `i` and shows it. */
export function selectMatch(i, view = viewOf()) {
  const st = key.getState(view.state);
  const m = st?.matches[i];
  if (!m) return false;
  const tr = view.state.tr.setSelection(TextSelection.create(view.state.doc, m.from, m.to)).setMeta(key, { on: true, current: i }).setMeta("addToHistory", false);
  view.dispatch(tr.scrollIntoView());
  notify(view);
  return true;
}

/** The next (dir 1) or previous (dir -1) match from the selection, wrapping around. */
export function findNext(dir = 1, view = viewOf()) {
  if (!view) return false;
  let st = key.getState(view.state);
  if (!st?.on) {
    refresh(view);
    st = key.getState(view.state);
  }
  const ms = st.matches;
  if (!ms.length) return false;
  const sel = view.state.selection;
  // Forward: the first match after the selection's start (at it, when nothing is selected);
  // backward: the last one before it. Past the end, from the other end.
  let i = dir > 0 ? ms.findIndex((m) => m.from > sel.from || (sel.empty && m.from === sel.from)) : ms.findLastIndex((m) => m.from < sel.from);
  if (i < 0) i = dir > 0 ? 0 : ms.length - 1;
  return selectMatch(i, view);
}

/** The replacement text of a match (\1… with wildcards, ^t for a tab, ^^ for ^). */
function replacementOf(m, text) {
  let r = text.replace(/\^\^/g, "\u0001").replace(/\^t/g, "\t").replace(/\u0001/g, "^");
  if (search.wildcards) r = r.replace(/\\(\d)/g, (_, n) => m.groups[Number(n) - 1] ?? "");
  return r;
}

/** Replaces the selected match (if the selection is one) and goes to the next. */
export function replaceOne(text, view = viewOf()) {
  const st = key.getState(view.state);
  const sel = view.state.selection;
  const m = st?.matches.find((x) => x.from === sel.from && x.to === sel.to);
  if (m) {
    const tr = view.state.tr.insertText(replacementOf(m, text), m.from, m.to);
    view.dispatch(tr);
  }
  refresh(view, -1);
  return findNext(1, view);
}

/** Replaces every match (one undo step); returns how many. */
export function replaceAll(text, view = viewOf()) {
  const ms = findAll(view.state.doc, regexOf());
  if (!ms.length) return 0;
  const tr = view.state.tr;
  for (const m of [...ms].reverse()) tr.insertText(replacementOf(m, text), m.from, m.to);
  view.dispatch(tr.scrollIntoView());
  refresh(view, -1);
  log.info(`replace all: ${ms.length} (${describe()})`);
  return ms.length;
}

/* ---------- Go To ---------- */

/** Things the Go To tab moves between: pages, headings, bookmarks, tables, pictures. */
export function targetsOf(doc, kind, outlineOf) {
  const out = [];
  doc.descendants((node, pos) => {
    if (kind === "table" && node.type.name === "table") out.push({ pos: pos + 1 });
    if (kind === "image" && node.type.name === "image") out.push({ pos, node: true });
    if (kind === "heading" && node.type.name === "paragraph" && outlineOf(node) !== null) out.push({ pos: pos + 1, label: node.textContent });
    if (kind === "bookmark" && node.type.name === "opaque" && node.attrs.kind === "bookmark") {
      const name = /w:name="([^"]*)"/.exec(node.attrs.xml)?.[1];
      if (name) out.push({ pos, label: name });
    }
    return true;
  });
  return out;
}

/** Puts the cursor at a target and shows it. */
export function goToPos(pos, view = viewOf(), node = false) {
  const doc = view.state.doc;
  const p = Math.max(0, Math.min(pos, doc.content.size));
  const sel = node && doc.nodeAt(p) ? NodeSelection.create(doc, p) : TextSelection.near(doc.resolve(p));
  view.dispatch(view.state.tr.setSelection(sel).scrollIntoView());
  view.focus();
}

/* ---------- the Find and Replace window (not modal) ---------- */

let win = null;

/** Opens the window on a tab: "find", "replace" or "goto". */
export function openFindWindow(tab = "find", go = {}) {
  if (!win) win = buildWindow(go);
  win.show(tab);
}

function buildWindow(go) {
  const box = el("section", { className: "dialog find-win", role: "dialog" });
  box.setAttribute("aria-label", t("scribe.find.title"));
  const title = el("div", { className: "find-head" }, el("span", { textContent: t("scribe.find.title") }));
  const close = el("button", { className: "find-x", type: "button", title: t("btn.close"), textContent: "×" });
  title.append(close);
  const bar = el("div", { className: "fc-tabs", role: "tablist" });
  const tabs = {};
  for (const k of ["find", "replace", "goto"]) {
    tabs[k] = el("button", { type: "button", className: "fc-tab", textContent: t(`scribe.find.tab.${k}`) });
    bar.append(tabs[k]);
  }
  const what = el("input", { type: "text", value: search.query });
  const repl = el("input", { type: "text" });
  const replRow = el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.find.with") }), repl);
  const opt = (k) => {
    const c = el("input", { type: "checkbox", checked: search[k] });
    c.addEventListener("change", () => {
      search[k] = c.checked;
      refresh();
    });
    return el("label", { className: "check" }, c, el("span", { textContent: t(`scribe.find.opt.${k}`) }));
  };
  const opts = el("div", { className: "find-opts" }, opt("matchCase"), opt("wholeWord"), opt("wildcards"));
  const count = el("span", { className: "find-count" });
  const status = (n, msg) => {
    count.textContent = msg ?? (search.query ? t(n === 1 ? "scribe.find.count.one" : "scribe.find.count", { n }) : "");
  };
  const btn = (label, fn, primary = false) => {
    const b = el("button", { type: "button", textContent: label, className: primary ? "primary" : "" });
    b.addEventListener("mousedown", (e) => e.preventDefault());
    b.addEventListener("click", fn);
    return b;
  };
  const next = () => {
    search.query = what.value;
    if (!findNext(1)) status(0, search.query ? t("scribe.find.none") : "");
  };
  const prev = () => {
    search.query = what.value;
    if (!findNext(-1)) status(0, search.query ? t("scribe.find.none") : "");
  };
  const findPane = el("div", { className: "find-pane" }, el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.find.what") }), what), replRow, opts);
  const findBtns = el("div", { className: "find-btns" }, count, btn(t("scribe.find.prev"), prev), btn(t("scribe.find.next"), next, true));
  const replBtns = el(
    "div",
    { className: "find-btns" },
    count,
    btn(t("scribe.find.replace"), () => {
      search.query = what.value;
      replaceOne(repl.value);
    }),
    btn(t("scribe.find.replaceAll"), () => {
      search.query = what.value;
      const n = replaceAll(repl.value);
      status(n, t("scribe.find.replaced", { n }));
    }),
    btn(t("scribe.find.next"), next, true),
  );
  // Go To
  const kinds = ["page", "heading", "bookmark", "table", "image"];
  const kindList = el("select", { size: 5, className: "find-kinds" });
  for (const k of kinds) kindList.add(new Option(t(`scribe.goto.${k}`), k));
  kindList.value = "page";
  const gotoIn = el("input", { type: "text" });
  const gotoLabel = el("span", { textContent: t("scribe.goto.enter.page") });
  kindList.addEventListener("change", () => {
    gotoLabel.textContent = t(`scribe.goto.enter.${kindList.value}`);
  });
  const goPane = el("div", { className: "find-goto" }, el("label", {}, el("span", { textContent: t("scribe.goto.what") }), kindList), el("label", { className: "fc-field" }, gotoLabel, gotoIn));
  const goStep = (dir) => {
    const v = viewOf();
    const kind = kindList.value;
    if (kind === "page") {
      const n = go.pages?.() ?? 1;
      const cur = go.pageOf?.(v.state.selection.from) ?? 0;
      let k = cur + dir;
      const typed = gotoIn.value.trim();
      if (dir === 0) {
        const m = /^([+-]?)(\d+)$/.exec(typed);
        if (!m) return;
        k = m[1] === "+" ? cur + Number(m[2]) : m[1] === "-" ? cur - Number(m[2]) : Number(m[2]) - 1;
      }
      k = Math.max(0, Math.min(n - 1, k));
      go.toPage?.(k);
      return;
    }
    const list = targetsOf(v.state.doc, kind, go.outlineOf ?? (() => null));
    if (!list.length) return status(0, t("scribe.goto.none"));
    const from = v.state.selection.from;
    let item;
    if (dir === 0 && gotoIn.value.trim()) {
      const typed = gotoIn.value.trim();
      item = /^\d+$/.test(typed) ? list[Number(typed) - 1] : list.find((x) => (x.label ?? "").toLowerCase() === typed.toLowerCase());
      if (!item) return status(0, t("scribe.goto.none"));
    } else if (dir >= 0) item = list.find((x) => x.pos > from) ?? list[0];
    else item = [...list].reverse().find((x) => x.pos < from - 1) ?? list[list.length - 1];
    goToPos(item.pos, v, item.node);
  };
  const goBtns = el("div", { className: "find-btns" }, btn(t("scribe.goto.prev"), () => goStep(-1)), btn(t("scribe.goto.next"), () => goStep(1)), btn(t("scribe.goto.go"), () => goStep(0), true));
  const body = el("div", { className: "find-body" });
  box.append(title, bar, body);
  let tab = "find";
  const show = (name) => {
    tab = name;
    for (const [k, b] of Object.entries(tabs)) b.setAttribute("aria-selected", String(k === name));
    if (name === "goto") body.replaceChildren(goPane, goBtns);
    else {
      replRow.hidden = name !== "replace";
      body.replaceChildren(findPane, name === "replace" ? replBtns : findBtns);
    }
    box.hidden = false;
    document.body.contains(box) || document.body.append(box);
    const v = viewOf();
    const sel = v?.state.selection;
    if (name !== "goto" && sel && !sel.empty && sel.to - sel.from < 200) {
      const text = v.state.doc.textBetween(sel.from, sel.to, " ");
      if (!text.includes("\n")) what.value = text;
    }
    (name === "goto" ? gotoIn : what).focus();
    (name === "goto" ? gotoIn : what).select();
    if (name !== "goto" && what.value) {
      search.query = what.value;
      status(refresh().length);
    }
  };
  for (const [k, b] of Object.entries(tabs)) b.addEventListener("click", () => show(k));
  what.addEventListener("input", () => {
    search.query = what.value;
    status(refresh().length);
  });
  const hide = () => {
    box.hidden = true;
    clearFind();
    viewOf()?.focus();
  };
  close.addEventListener("click", hide);
  // Ctrl+Z / Ctrl+Y right after a replacement undo it in the document (the focus is still in
  // the window); once the fields are typed in again they undo the typing.
  let docTurn = false;
  for (const b of [...replBtns.querySelectorAll("button")].slice(0, 2)) b.addEventListener("click", () => (docTurn = true));
  for (const f of [what, repl]) f.addEventListener("input", () => (docTurn = false));
  box.addEventListener("keydown", (e) => {
    e.stopPropagation();
    const k = e.key.toLowerCase();
    if (docTurn && (e.ctrlKey || e.metaKey) && !e.altKey && (k === "z" || k === "y")) {
      e.preventDefault();
      const v = viewOf();
      const back = k === "z" && !e.shiftKey;
      if (v && (back ? undo : redo)(v.state, v.dispatch)) {
        log.info(back ? "undo from the find window" : "redo from the find window");
        refresh(v, -1);
      }
      return;
    }
    if (e.key === "Escape") hide();
    else if (e.key === "Enter" && e.target.tagName === "INPUT") {
      e.preventDefault();
      if (tab === "goto") goStep(0);
      else if (e.shiftKey) prev();
      else next();
    }
  });
  onResults((ms) => {
    if (!box.hidden && tab !== "goto") status(ms.length);
  });
  // The window moves with its title bar
  title.addEventListener("mousedown", (e) => {
    if (e.target === close) return;
    const r = box.getBoundingClientRect();
    const dx = e.clientX - r.left;
    const dy = e.clientY - r.top;
    const move = (ev) => {
      box.style.left = `${Math.max(0, ev.clientX - dx)}px`;
      box.style.top = `${Math.max(0, ev.clientY - dy)}px`;
      box.style.right = "auto";
    };
    const up = () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
    e.preventDefault();
  });
  return { show, box };
}
