// Anacleth Scribe: the editing surface (PAG-TXT-001/002/003). A ProseMirror view on the page,
// with history (XCT-UND-001), keyboard (PAG-KEY-003..008), formatting marks and the commands
// the ribbon uses. The core keeps a copy of the document (see src-tauri/src/scribe.rs).
import { Node as PMNode, Slice, Fragment } from "../../vendor/prosemirror-model/index.js";
import { EditorState, Plugin, PluginKey, TextSelection, Selection } from "../../vendor/prosemirror-state/index.js";
import { EditorView, Decoration, DecorationSet } from "../../vendor/prosemirror-view/index.js";
import { closeHistory, history, undo, redo, undoDepth, redoDepth } from "../../vendor/prosemirror-history/index.js";
import { keymap } from "../../vendor/prosemirror-keymap/index.js";
import { baseKeymap, selectAll, splitBlockAs } from "../../vendor/prosemirror-commands/index.js";
import { dropCursor } from "../../vendor/prosemirror-dropcursor/index.js";
import { backend } from "../bridge.js";
import { t } from "../i18n.js";
import { logger } from "../log.js";
import { setFocusHome } from "../ui.js";
import { docTextStyle, INDENT_STEP, schema, TOGGLES } from "./schema.js";
import { tabsPlugin } from "./tabs.js";
import { layoutPlugin, schedule as relayout, sectionsPlugin } from "./layout.js";
import { setTableView, tableKeys, tablePlugins } from "./tables.js";
import { imagesPlugin, setImageView } from "./images.js";
import { findPlugin } from "./find.js";
import { linksPlugin } from "./links.js";
import { fieldsPlugin } from "./fields.js";
import { tocPlugin } from "./toc.js";
import { notesPlugin } from "./notes.js";
import {
  allStyles, defaultId, ensureStyle, marksToProps, paragraphStyleId, resolveCharacter, resolveParagraph, styleById, stylesPlugin,
} from "./styles.js";
import {
  BULLETS, bulletLevels, effectiveParagraph, kindOf, levelOf, listsPlugin, newList, numberLevels, NUMBERS, numOf, restartList, withLevel,
} from "./lists.js";

const log = logger("scribe");
let view = null; // the editor commands act on: the text, or a header or footer being edited
let mainView = null; // the document's text
const listeners = []; // called with (state, docChanged) after every transaction
let onEdited = () => {};

/** Font sizes of the size box and of grow/shrink (PAG-TXT-007). */
export const SIZES = [8, 9, 10, 10.5, 11, 12, 14, 16, 18, 20, 22, 24, 26, 28, 36, 48, 72];

export const getView = () => view;
/** The document's own editor (not a header or footer being edited). */
export const mainViewOf = () => mainView;
/** Commands and the ribbon act on `v` (a header or footer editor) until `useView(null)`. */
export function useView(v) {
  view = v ?? mainView;
}
/** Tells the ribbon about a change in another editor (headers and footers). */
export function notifyListeners(state, docChanged) {
  for (const fn of listeners) fn(state, docChanged);
}
export const getState = () => view?.state;
export function onChange(fn) {
  listeners.push(fn);
}
/** Short messages for the status bar (set by main.js). */
let notice = () => {};
export function setNotice(fn) {
  notice = fn;
}
export const focus = () => view?.focus();

/** The document's default font and size (marks without a font or size show these). */
export function docDefaults(state = view?.state) {
  const a = state?.doc.attrs ?? {};
  return { font: a.font ?? "Calibri", size: a.size ?? 11 };
}

/* ---------- character formatting ---------- */

/** Marks that apply at the selection: stored marks, or those of the text before the cursor. */
function cursorMarks(state) {
  return state.storedMarks ?? state.selection.$from.marks();
}

/** What the formatting of each run of the selection depends on: its marks and its paragraph. */
function runContexts(state) {
  const sel = state.selection;
  const out = [];
  if (!sel.empty) {
    for (const r of sel.ranges) {
      state.doc.nodesBetween(r.$from.pos, r.$to.pos, (node, _pos, parent) => {
        if (node.isText) out.push({ marks: node.marks, para: parent });
      });
    }
  }
  if (!out.length) out.push({ marks: cursorMarks(state), para: sel.$from.parent });
  return out;
}

/** Run properties that come from styles (paragraph style, then character style) and defaults. */
function baseProps(doc, para, marks) {
  const d = docDefaults({ doc });
  const p = para?.type === schema.nodes.paragraph ? resolveParagraph(doc, para.attrs.style).r : {};
  const cs = marks.find((m) => m.type === schema.marks.cstyle);
  return { font: d.font, size: d.size, ...p, ...(cs ? resolveCharacter(doc, cs.attrs.id) : {}) };
}

/** The formatting styles give at the cursor, without direct formatting (fonts and sizes that
 *  equal it are not stored as direct formatting). */
export function baseFormat(state = view.state) {
  const c = runContexts(state)[0];
  return baseProps(state.doc, c.para, c.marks);
}

/** Text nodes inside the selection, each with its marks (empty selection: none). */
function textRuns(state) {
  const runs = [];
  for (const r of state.selection.ranges) {
    state.doc.nodesBetween(r.$from.pos, r.$to.pos, (node) => {
      if (node.isText) runs.push(node);
    });
  }
  return runs;
}

/**
 * The formatting the ribbon shows: for each property, its value when the whole selection
 * agrees, otherwise undefined ("mixed": the box stays blank, as in the reference).
 */
export function formatAt(state = view.state) {
  const doc = state.doc;
  const ctxs = runContexts(state);
  // Effective values: styles, then the run's own marks (PAG-STY-001 resolution order)
  const effs = ctxs.map((c) => ({ ...baseProps(doc, c.para, c.marks), ...marksToProps(c.marks.filter((m) => m.type !== schema.marks.cstyle), {}, doc) }));
  const pick = (fn) => {
    const vals = effs.map(fn);
    return vals.every((v) => v === vals[0]) ? vals[0] : undefined;
  };
  const paras = paragraphsOf(state).filter((p) => p.node.type === schema.nodes.paragraph);
  const effPara = paras.map((p) => effectiveParagraph(doc, p.node.attrs));
  const alignVals = effPara.map((a) => a.align ?? "left");
  const styles = paras.map((p) => paragraphStyleId(doc, p.node.attrs));
  const cstyles = ctxs.map((c) => c.marks.find((m) => m.type === schema.marks.cstyle)?.attrs.id ?? null);
  return {
    font: pick((e) => e.font),
    size: pick((e) => e.size),
    bold: pick((e) => Boolean(e.bold)),
    italic: pick((e) => Boolean(e.italic)),
    underline: pick((e) => e.underline?.style ?? null),
    strike: pick((e) => Boolean(e.strike)),
    script: pick((e) => e.script ?? null),
    color: pick((e) => e.color ?? null),
    highlight: pick((e) => e.highlight ?? null),
    underlineColor: pick((e) => e.underline?.color ?? null),
    dstrike: pick((e) => Boolean(e.dstrike)),
    caps: pick((e) => Boolean(e.caps)),
    smallcaps: pick((e) => Boolean(e.smallcaps)),
    hidden: pick((e) => Boolean(e.hidden)),
    shading: pick((e) => e.shading ?? null),
    align: alignVals.every((v) => v === alignVals[0]) ? alignVals[0] : undefined,
    style: styles.every((v) => v === styles[0]) ? styles[0] : undefined,
    cstyle: cstyles.every((v) => v === cstyles[0]) ? cstyles[0] : undefined,
  };
}

/** Paragraph values shown by the ribbon and the Paragraph dialog: the direct value or the
 *  document default, undefined when the selected paragraphs differ. */
export function paragraphFormat(state = view.state) {
  const paras = paragraphsOf(state)
    .filter((p) => p.node.type === schema.nodes.paragraph)
    .map((p) => effectiveParagraph(state.doc, p.node.attrs));
  const eff = (a) => paragraphValues(a, state.doc.attrs);
  const all = paras.map(eff);
  const out = {};
  for (const k of Object.keys(all[0] ?? eff({}))) out[k] = all.every((x) => x[k] === all[0][k]) ? all[0][k] : undefined;
  if (out.tabs !== undefined) out.tabs = JSON.parse(out.tabs);
  return out;
}

/** The values the Paragraph dialog shows for effective attributes (tabs as JSON text). */
export function paragraphValues(a, d) {
  return {
    align: a.align ?? "left",
    indent: a.indent ?? 0,
    right: a.right ?? 0,
    first: a.first ?? 0,
    before: a.beforeAuto ? "auto" : (a.before ?? 0),
    after: a.afterAuto ? "auto" : (a.after ?? d.after ?? 0),
    line: a.line ?? d.line ?? 240,
    lineRule: a.line ? (a.lineRule ?? "auto") : "auto",
    contextual: a.contextual ?? false,
    widowControl: a.widowControl ?? true,
    keepNext: a.keepNext ?? false,
    keepLines: a.keepLines ?? false,
    pageBreakBefore: a.pageBreakBefore ?? false,
    noLineNumbers: a.noLineNumbers ?? false,
    noHyphen: a.noHyphen ?? false,
    outline: a.outline ?? null,
    tabs: JSON.stringify(a.tabs ?? []),
  };
}

/**
 * Sets (attrs) or removes (null) a mark on the selection; with an empty selection it applies
 * to what is typed next. `label` names the change in the log.
 */
export function setMark(name, attrs) {
  const type = schema.marks[name];
  const { state } = view;
  const tr = state.tr;
  if (TOGGLES.includes(name)) toggleTr(tr, state, name, Boolean(attrs) && !attrs.off);
  else if (state.selection.empty) {
    tr.removeStoredMark(type);
    if (attrs) tr.addStoredMark(type.create(attrs));
    // removeStoredMark with no stored marks keeps those of the text: set them explicitly
    if (!attrs && !state.storedMarks) tr.setStoredMarks(type.removeFromSet(state.selection.$from.marks()));
  } else {
    for (const r of state.selection.ranges) {
      tr.removeMark(r.$from.pos, r.$to.pos, type);
      if (attrs) tr.addMark(r.$from.pos, r.$to.pos, type.create(attrs));
    }
  }
  log.debug(`mark ${name} ${attrs ? JSON.stringify(attrs) : "off"}`);
  view.dispatch(tr.scrollIntoView());
  view.focus();
  return true;
}

/** Several marks at once, one undo step (Font dialog): [[name, attrs | null], …]. */
export function setMarks(pairs) {
  const { state } = view;
  const tr = state.tr;
  if (state.selection.empty) {
    let marks = cursorMarks(state);
    for (const [name, attrs] of pairs) {
      const type = schema.marks[name];
      marks = type.removeFromSet(marks);
      if (attrs) marks = type.create(attrs).addToSet(marks);
    }
    tr.setStoredMarks(marks);
    for (const [name, attrs] of pairs) if (TOGGLES.includes(name)) toggleTr(tr, tr, name, Boolean(attrs) && !attrs.off);
  } else {
    for (const r of state.selection.ranges)
      for (const [name, attrs] of pairs) {
        if (TOGGLES.includes(name)) continue;
        const type = schema.marks[name];
        tr.removeMark(r.$from.pos, r.$to.pos, type);
        if (attrs) tr.addMark(r.$from.pos, r.$to.pos, type.create(attrs));
      }
    for (const [name, attrs] of pairs) if (TOGGLES.includes(name)) toggleTr(tr, state, name, Boolean(attrs) && !attrs.off);
  }
  log.debug(`marks ${pairs.map(([n, a]) => `${n}=${a ? JSON.stringify(a) : "off"}`).join(" ")}`);
  view.dispatch(tr.scrollIntoView());
  view.focus();
}

/**
 * An on/off property (bold, italic…) set to `on` for the selection: where the styles already
 * give that value the direct mark goes away, otherwise a mark says on or off (w:b w:val="0").
 * `src` is the state (or transaction) whose selection and stored marks are read.
 */
function toggleTr(tr, src, name, on) {
  const type = schema.marks[name];
  const doc = tr.doc;
  const sel = src.selection;
  if (sel.empty) {
    const marks = tr.storedMarks ?? src.storedMarks ?? sel.$from.marks();
    const base = Boolean(baseProps(doc, sel.$from.parent, marks)[name]);
    let next = type.removeFromSet(marks);
    if (base !== on) next = type.create({ off: !on }).addToSet(next);
    tr.setStoredMarks(next);
    return;
  }
  for (const r of sel.ranges) {
    doc.nodesBetween(r.$from.pos, r.$to.pos, (node, pos, parent) => {
      if (!node.isText) return true;
      const from = Math.max(pos, r.$from.pos), to = Math.min(pos + node.nodeSize, r.$to.pos);
      const base = Boolean(baseProps(doc, parent, node.marks)[name]);
      tr.removeMark(from, to, type);
      if (base !== on) tr.addMark(from, to, type.create({ off: !on }));
      return false;
    });
  }
}

/** Bold, italic, strikethrough: on unless the whole selection already has it. */
export function toggle(name) {
  const on = formatAt()[name];
  return setMark(name, on === true ? null : {});
}

export function toggleUnderline(style = "single") {
  const cur = formatAt().underline;
  return setMark("underline", cur === style ? null : { style });
}

export function toggleScript(v) {
  return setMark("script", formatAt().script === v ? null : { v });
}

/** Font size of each run changed by `step` (a size step, ±1 point with `points`). */
export function stepSize(dir, points = false) {
  const next = (cur) => {
    if (points) return Math.min(1638, Math.max(1, Math.round(cur) + dir));
    return dir > 0 ? SIZES.find((s) => s > cur) ?? Math.min(1638, Math.ceil(cur / 10) * 10 + 10) : [...SIZES].reverse().find((s) => s < cur) ?? Math.max(1, cur - 1);
  };
  const { state } = view;
  const type = schema.marks.size;
  const tr = state.tr;
  if (state.selection.empty) {
    const cur = cursorMarks(state).find((m) => m.type === type)?.attrs.pt ?? baseFormat(state).size;
    tr.addStoredMark(type.create({ pt: next(cur) }));
  } else {
    for (const r of state.selection.ranges) {
      state.doc.nodesBetween(r.$from.pos, r.$to.pos, (node, pos, parent) => {
        if (!node.isText) return;
        const from = Math.max(pos, r.$from.pos), to = Math.min(pos + node.nodeSize, r.$to.pos);
        const cur = type.isInSet(node.marks)?.attrs.pt ?? baseProps(state.doc, parent, node.marks).size;
        tr.addMark(from, to, type.create({ pt: next(cur) }));
      });
    }
  }
  view.dispatch(tr.scrollIntoView());
  view.focus();
  return true;
}

/** Removes character formatting (Ctrl+Space; PAG-TXT-016); hyperlinks stay. `paragraphs`
 *  also resets alignment and indents. */
export function clearFormatting(paragraphs = false) {
  const { state } = view;
  const tr = state.tr;
  const link = schema.marks.link;
  if (state.selection.empty) tr.setStoredMarks(cursorMarks(state).filter((m) => m.type === link));
  else
    for (const r of state.selection.ranges)
      for (const type of Object.values(schema.marks)) if (type !== link) tr.removeMark(r.$from.pos, r.$to.pos, type);
  // "Clear All Formatting" also gives the paragraphs the default style (PAG-TXT-016)
  if (paragraphs) for (const p of paragraphsOf(state)) tr.setNodeMarkup(p.pos, null, { ...p.node.attrs, ...Object.fromEntries(PARA_FORMAT.map((k) => [k, null])), style: null });
  log.debug(`clear formatting${paragraphs ? " (with paragraphs)" : ""}`);
  view.dispatch(tr.scrollIntoView());
  view.focus();
  return true;
}

/* ---------- paragraph formatting ---------- */

/** Paragraphs touched by the selection (each range of a cell selection), with their positions. */
function paragraphsOf(state) {
  const out = [];
  const seen = new Set();
  for (const r of state.selection.ranges) {
    state.doc.nodesBetween(r.$from.pos, Math.max(r.$to.pos, r.$from.pos), (node, pos) => {
      if (node.type === schema.nodes.paragraph) {
        if (!seen.has(pos)) out.push({ node, pos });
        seen.add(pos);
        return false;
      }
      return true;
    });
  }
  return out.sort((a, b) => a.pos - b.pos);
}

/** Changes the selected paragraphs: `patch(attrs)` returns the attributes to change. */
export function setParagraphs(patch, label, docAttrs = null) {
  const { state } = view;
  const tr = state.tr;
  for (const [k, v] of Object.entries(docAttrs ?? {})) tr.setDocAttribute(k, v);
  for (const p of paragraphsOf(state)) tr.setNodeMarkup(p.pos, null, { ...p.node.attrs, ...patch(p.node.attrs) });
  log.debug(`paragraph ${label}`);
  view.dispatch(tr.scrollIntoView());
  view.focus();
  return true;
}

/** Alignment (PAG-PAR-001). As in the reference, the same key again goes back to left. */
export function align(value) {
  const cur = formatAt().align;
  const v = value === "left" || cur === value ? null : value;
  return setParagraphs(() => ({ align: v }), `align ${v ?? "left"}`);
}

/** Left indent by one step (Ctrl+M / Ctrl+Shift+M; PAG-PAR-002). */
export function indent(dir) {
  if (allInList(view.state)) return setListLevel(dir);
  return setParagraphs((a) => ({ indent: Math.max(0, Math.min(31680, (Math.round((a.indent ?? 0) / INDENT_STEP) + dir) * INDENT_STEP)) }), `indent ${dir}`);
}

/** Hanging indent by one step (Ctrl+T / Ctrl+Shift+T): the text moves, the first line stays. */
export function hanging(dir) {
  return setParagraphs((a) => {
    const hang = Math.max(0, -(a.first ?? 0));
    const next = Math.max(0, hang + dir * INDENT_STEP);
    const left = Math.max(0, (a.indent ?? 0) + (next - hang));
    return { indent: left || null, first: next ? -next : null };
  }, `hanging ${dir}`);
}

/** Line spacing as a multiple (Ctrl+1, Ctrl+5, Ctrl+2; PAG-PAR-004). */
export function lineSpacing(multiple) {
  return setParagraphs(() => ({ line: Math.round(multiple * 240), lineRule: "auto" }), `line spacing ${multiple}`);
}

/** Adds or removes the space before / after the paragraphs (12 pt before, 8 pt after… as the reference's menu). */
export function toggleSpace(which) {
  const f = paragraphFormat();
  const has = which === "before" ? f.before !== 0 && f.before !== undefined : f.after !== 0 && f.after !== undefined;
  const value = has ? 0 : which === "before" ? 240 : 160;
  return setParagraphs(() => ({ [which]: value, [`${which}Auto`]: null }), `space ${which} ${value}`);
}

/** Direct paragraph formatting the user can see and set (Ctrl+Q removes it). */
const PARA_FORMAT = ["align", "indent", "right", "first", "before", "after", "beforeAuto", "afterAuto", "line", "lineRule", "contextual", "keepNext", "keepLines", "pageBreakBefore", "widowControl", "noLineNumbers", "noHyphen", "tabs", "outline", "ind", "spc"];

/** Ctrl+Q: removes direct paragraph formatting (PAG-TXT-016). */
export function clearParagraph() {
  return setParagraphs(() => Object.fromEntries(PARA_FORMAT.map((k) => [k, null])), "clear formatting");
}

/* ---------- copying formatting (PAG-TXT-016) ---------- */

let painter = null; // {marks, para, withPara, keep}
let copiedMarks = null; // Ctrl+Alt+C
const painterListeners = [];
export const painterActive = () => Boolean(painter);
export function onPainter(fn) {
  painterListeners.push(fn);
}

/** The formatting where the selection starts: marks (without links) and the paragraph. */
function formatHere(state) {
  const sel = state.selection;
  let marks = cursorMarks(state);
  if (!sel.empty) {
    const first = textRuns(state)[0];
    if (first) marks = first.marks;
  }
  const $p = sel.$from;
  const para = $p.parent.type === schema.nodes.paragraph ? $p.parent.attrs : null;
  // The paragraph's formatting goes too when the cursor is in it or the whole paragraph is selected
  const whole = !sel.empty && sel.$from.parentOffset === 0 && sel.$to.parentOffset === sel.$to.parent.content.size;
  return { marks: marks.filter((m) => m.type !== schema.marks.link), para, withPara: sel.empty || whole };
}

/** Format Painter: picks up the formatting; `keep` (double click) stays on until Esc. */
export function startPainter(keep = false) {
  painter = { ...formatHere(view.state), keep };
  refreshLook();
  log.debug(`format painter on${keep ? " (kept)" : ""}`);
  for (const fn of painterListeners) fn(true);
  view.focus();
}
export function stopPainter() {
  if (!painter) return;
  painter = null;
  refreshLook();
  log.debug("format painter off");
  for (const fn of painterListeners) fn(false);
}

/** The word around an empty selection (formatting applies to it, as in the reference). */
function wordRange(state) {
  const { $from } = state.selection;
  const text = $from.parent.textBetween(0, $from.parent.content.size, "\n", "\ufffc");
  let a = $from.parentOffset, b = a;
  while (a > 0 && /[\p{L}\p{N}_'’-]/u.test(text[a - 1])) a--;
  while (b < text.length && /[\p{L}\p{N}_'’-]/u.test(text[b])) b++;
  const start = $from.start();
  return { from: start + a, to: start + b };
}

/** Applies copied formatting; false when the text already had it (nothing changed). */
function applyFormat(fmt, withPara) {
  const { state } = view;
  const tr = state.tr;
  let { from, to } = state.selection;
  if (from === to) ({ from, to } = wordRange(state));
  if (from < to) {
    for (const type of Object.values(schema.marks)) if (type !== schema.marks.link) tr.removeMark(from, to, type);
    for (const m of fmt.marks) tr.addMark(from, to, m);
  }
  if (withPara && fmt.para) {
    const keep = (a) => ({ ppr: a.ppr, sect: a.sect });
    for (const p of paragraphsOf(state)) tr.setNodeMarkup(p.pos, null, { ...fmt.para, ...keep(p.node.attrs) });
  }
  if (tr.doc.eq(state.doc)) {
    notice(t("scribe.format.same"));
    return false;
  }
  view.dispatch(tr.scrollIntoView());
  return true;
}

/** Classes of the text element follow the state (an empty transaction recomputes them). */
function refreshLook() {
  view.dispatch(view.state.tr.setMeta("addToHistory", false));
}

/** The mouse was released on the text while the painter is on. */
function paintNow() {
  if (!painter) return;
  // The selection made by dragging reaches the editor through the browser's selection
  // events, which can arrive after the mouse is released: read it from the page now.
  view.domObserver?.flush?.();
  const changed = applyFormat(painter, painter.withPara);
  const { from, to } = view.state.selection;
  log.debug(`format painted on ${from}-${to}${changed ? "" : " (no change)"}: ${painter.marks.map((m) => m.type.name).join(", ") || "plain"}${painter.withPara ? " + paragraph" : ""}`);
  if (!painter.keep) stopPainter();
}

export function copyFormat() {
  copiedMarks = formatHere(view.state);
  log.debug(`character formatting copied: ${copiedMarks.marks.map((m) => m.type.name).join(", ") || "plain"}`);
  notice(t("scribe.format.copied"));
  return true;
}
export function pasteFormat() {
  if (!copiedMarks) {
    log.debug("character formatting paste: nothing copied");
    notice(t("scribe.format.none"));
    return true;
  }
  const changed = applyFormat(copiedMarks, false);
  log.debug(`character formatting pasted${changed ? "" : " (no change)"}: ${copiedMarks.marks.map((m) => m.type.name).join(", ") || "plain"}`);
  return true;
}

/* ---------- dialogs (opened by dialogs.js, which registers itself) ---------- */

const openers = {};
export function setOpeners(o) {
  Object.assign(openers, o);
}
const open = (name) => () => {
  openers[name]?.();
  return true;
};

/* ---------- history and clipboard ---------- */

export const canUndo = () => (view ? undoDepth(view.state) > 0 : false);
export const canRedo = () => (view ? redoDepth(view.state) > 0 : false);
export function runUndo(again = false) {
  (again ? redo : undo)(view.state, view.dispatch);
  view.focus();
}

let plainPaste = false;
/** Ribbon Cut/Copy/Paste: the page's own commands, so the editor handles them as the keys. */
export function clipboard(command, textOnly = false) {
  view.focus();
  plainPaste = command === "paste" && textOnly;
  const ok = document.execCommand(command);
  plainPaste = false;
  log.debug(`clipboard ${command}${textOnly ? " (text only)" : ""}: ${ok ? "done" : "refused"}`);
  return ok;
}

/** Ctrl+Shift+V: keep text only (XCT-CLP-004). */
function pastePlainKey() {
  plainPaste = true;
  setTimeout(() => (plainPaste = false), 500); // the paste event follows the key at once
  return false; // let the browser paste, our handler then drops the formatting
}

/** Plain text → paragraphs with the formatting at the cursor (lines become paragraphs). */
function textSlice(text, state) {
  const marks = cursorMarks(state);
  const paras = text.replace(/\r\n?/g, "\n").split("\n").map((line) => schema.nodes.paragraph.create(null, line ? schema.text(line, marks) : null));
  return new Slice(Fragment.from(paras), 1, 1);
}

/* ---------- lists (PAG-LST-001/003/008) ---------- */

/** The style id of "List Paragraph" in this document (added from the built-ins when needed). */
function listParagraphStyle(tr) {
  const ref = allStyles(tr.doc).find((st) => st.name.toLowerCase() === "list paragraph");
  if (!ref) return null;
  const e = ensureStyle(tr.doc, ref);
  if (e.styles) tr.setDocAttribute("styles", e.styles);
  return e.id;
}

/**
 * Paragraph attributes out of the list: a list the style gives is cancelled (numId 0) and the
 * paragraph goes back to its style's indents (list items from files carry the list's indents as
 * direct formatting, which would keep the paragraph where the item was).
 */
function withoutList(doc, attrs) {
  const fromStyle = resolveParagraph(doc, attrs.style).p.num;
  const lp = styleById(doc, attrs.style)?.name?.toLowerCase() === "list paragraph";
  return { ...attrs, num: fromStyle?.id ? { id: 0, lvl: 0 } : null, style: lp ? null : attrs.style, indent: null, first: null };
}

/** Every paragraph of a document (those in table cells too), in reading order. */
function eachParagraph(doc, fn) {
  doc.descendants((node, pos) => {
    if (node.type === schema.nodes.paragraph) {
      fn(node, pos);
      return false;
    }
    return !node.isTextblock;
  });
}

function allInList(state) {
  const paras = paragraphsOf(state).filter((p) => p.node.type === schema.nodes.paragraph);
  return paras.length > 0 && paras.every((p) => numOf(state.doc, p.node.attrs));
}

/** The list membership at the cursor ({id, lvl, pos}) or null. */
export function listAt(state = view.state) {
  const { $from } = state.selection;
  if ($from.parent.type !== schema.nodes.paragraph) return null;
  const num = numOf(state.doc, $from.parent.attrs);
  return num ? { ...num, pos: $from.before(), kind: kindOf(state.doc, num) } : null;
}

const last = { bullet: BULLETS[0], number: NUMBERS[0] };
export const lastList = last;

/**
 * Bullets or Numbering (`kind`): the selected paragraphs become a list, or stop being one when
 * they already are and no format is given. `spec` is a bullet glyph, a number format or a
 * multilevel preset ({levels()}); without it the last one used. A format chosen for paragraphs
 * of one list re-formats the whole list.
 */
export function toggleList(kind, spec = null) {
  const { state } = view;
  const doc = state.doc;
  const paras = paragraphsOf(state).filter((p) => p.node.type === schema.nodes.paragraph);
  if (!paras.length) return false;
  const nums = paras.map((p) => numOf(doc, p.node.attrs));
  const tr = state.tr;
  if (!spec && kind !== "multi" && nums.every((n) => n && kindOf(doc, n) === kind)) {
    for (const p of paras) tr.setNodeMarkup(p.pos, null, withoutList(doc, p.node.attrs));
    log.debug(`list ${kind} off`);
    view.dispatch(closeHistory(tr).scrollIntoView());
    view.focus();
    return true;
  }
  if (spec && kind !== "multi") last[kind] = spec;
  let id = null;
  // Without a chosen format, a list just above of the same kind goes on (PAG-LST-001)
  if (!spec && kind !== "multi") {
    const $p = state.doc.resolve(paras[0].pos);
    const idx = $p.index();
    const before = idx > 0 ? $p.parent.child(idx - 1) : null;
    const prev = before?.type === schema.nodes.paragraph ? numOf(doc, before.attrs) : null;
    if (prev && kindOf(doc, prev) === kind) id = prev.id;
  }
  if (id === null) {
    const levels = kind === "bullet" ? bulletLevels(spec ?? last.bullet) : kind === "number" ? numberLevels(spec ?? last.number) : spec.levels();
    const made = newList(doc, levels);
    tr.setDocAttribute("numbering", made.numbering);
    id = made.id;
  }
  // Paragraphs of one list given a new format: the whole list changes
  const one = nums.every((n) => n && n.id === nums[0].id) ? nums[0].id : null;
  const targets = [];
  if (spec && one !== null) eachParagraph(doc, (node, pos) => numOf(doc, node.attrs)?.id === one && targets.push({ node, pos }));
  else targets.push(...paras);
  const lp = listParagraphStyle(tr);
  const def = defaultId(doc);
  for (const p of targets) {
    const a = p.node.attrs;
    const old = numOf(doc, a);
    const style = lp && (!a.style || a.style === def) ? lp : a.style;
    tr.setNodeMarkup(p.pos, null, { ...a, style, num: { id, lvl: old?.lvl ?? 0 }, indent: null, first: null });
  }
  log.debug(`list ${kind} on (list ${id})`);
  view.dispatch(closeHistory(tr).scrollIntoView());
  view.focus();
  return true;
}

/** Moves list items one level down (1) or up (-1): Tab, Shift+Tab, Increase/Decrease Indent. */
export function setListLevel(delta) {
  const { state } = view;
  const tr = state.tr;
  let changed = false;
  for (const p of paragraphsOf(state)) {
    if (p.node.type !== schema.nodes.paragraph) continue;
    const num = numOf(state.doc, p.node.attrs);
    if (!num) continue;
    const lvl = Math.max(0, Math.min(8, num.lvl + delta));
    if (lvl === num.lvl) continue;
    // The level's indents apply: direct ones (kept from files) would hold the item in place
    tr.setNodeMarkup(p.pos, null, { ...p.node.attrs, num: { id: num.id, lvl }, indent: null, first: null });
    changed = true;
  }
  if (changed) {
    log.debug(`list level ${delta > 0 ? "down" : "up"}`);
    view.dispatch(closeHistory(tr).scrollIntoView());
  }
  view.focus();
  return true;
}

/** Paragraphs from `from` on that belong to list instance `id`, moved to instance `to`. */
function moveInstance(tr, doc, from, id, to) {
  eachParagraph(doc, (node, pos) => {
    if (pos < from) return;
    const n = numOf(doc, node.attrs);
    if (n?.id === id) tr.setNodeMarkup(pos, null, { ...node.attrs, num: { id: to, lvl: n.lvl } });
  });
}

/** Restart at `value` (1: Restart at 1; Set Numbering Value) from the item at the cursor (PAG-LST-003). */
export function restartNumbering(value = 1) {
  const at = listAt();
  if (!at) return false;
  const { state } = view;
  const made = restartList(state.doc, at.id, at.lvl, value);
  if (!made) return false;
  const tr = state.tr.setDocAttribute("numbering", made.numbering);
  moveInstance(tr, state.doc, at.pos, at.id, made.id);
  log.debug(`numbering restarted at ${value}`);
  view.dispatch(closeHistory(tr).scrollIntoView());
  view.focus();
  return true;
}

/** Continue Numbering: the item at the cursor (and the rest of its list) joins the list above. */
export function continueNumbering() {
  const at = listAt();
  if (!at) return false;
  const { state } = view;
  const doc = state.doc;
  let prev = null;
  eachParagraph(doc, (node, pos) => {
    if (pos >= at.pos) return;
    const n = numOf(doc, node.attrs);
    if (n && n.id !== at.id && kindOf(doc, n) === at.kind) prev = n.id;
  });
  if (prev === null) return false;
  const tr = state.tr;
  moveInstance(tr, doc, at.pos, at.id, prev);
  log.debug("numbering continued");
  view.dispatch(closeHistory(tr).scrollIntoView());
  view.focus();
  return true;
}

/** Adjust List Indents: number position, text indent and what follows the number (PAG-LST-008). */
export function adjustListLevel(patch) {
  const at = listAt();
  if (!at) return false;
  const defs = withLevel(view.state.doc, at.id, at.lvl, patch);
  if (!defs) return false;
  const doc = view.state.doc;
  const tr = view.state.tr.setDocAttribute("numbering", defs);
  // Items of that level drop their direct indents (files keep the list's indents on each item)
  const absOf = (id) => doc.attrs.numbering?.nums?.[id]?.abs;
  eachParagraph(doc, (node, pos) => {
    const n = numOf(doc, node.attrs);
    if (n && n.lvl === at.lvl && absOf(n.id) === absOf(at.id) && (node.attrs.indent != null || node.attrs.first != null))
      tr.setNodeMarkup(pos, null, { ...node.attrs, indent: null, first: null });
  });
  view.dispatch(closeHistory(tr));
  log.debug("list indents adjusted");
  view.focus();
  return true;
}
export const listLevelAt = () => {
  const at = listAt();
  return at ? levelOf(view.state.doc, at) : null;
};

/** Typing "1." "a)" "*" "-" ">" and a space at the start of a paragraph starts a list (PAG-LST-002). */
function autoList(v, from, to, text) {
  if (text !== " " || from !== to) return false;
  const state = v.state;
  const $from = state.doc.resolve(from);
  const para = $from.parent;
  if (para.type !== schema.nodes.paragraph || numOf(state.doc, para.attrs)) return false;
  const before = para.textBetween(0, $from.parentOffset, "\n", "\ufffc");
  if (before.length !== $from.parentOffset) return false;
  let kind = "number";
  let spec = null;
  let start = 1;
  let m;
  if ((m = before.match(/^(\d{1,3})([.)])$/))) (spec = { fmt: "decimal", text: `%1${m[2]}` }), (start = Number(m[1]));
  else if ((m = before.match(/^(i|I)([.)])$/))) spec = { fmt: m[1] === "i" ? "lowerRoman" : "upperRoman", text: `%1${m[2]}` };
  else if ((m = before.match(/^([a-z])([.)])$/))) (spec = { fmt: "lowerLetter", text: `%1${m[2]}` }), (start = m[1].charCodeAt(0) - 96);
  else if ((m = before.match(/^([A-Z])\.$/))) (spec = { fmt: "upperLetter", text: "%1." }), (start = m[1].charCodeAt(0) - 64);
  else if (before === "*" || before === "-" || before === ">") (kind = "bullet"), (spec = { "*": "•", "-": "–", ">": "➢" }[before]);
  else return false;
  // The space is typed as usual; the conversion is a step of its own (Ctrl+Z gives "1. " back)
  v.dispatch(state.tr.insertText(" ", from, to));
  const s2 = v.state;
  const tr = closeHistory(s2.tr);
  const start0 = $from.start();
  tr.delete(start0, start0 + before.length + 1);
  const doc = s2.doc;
  const idx = $from.index($from.depth - 1);
  const prevNode = idx > 0 ? $from.node($from.depth - 1).child(idx - 1) : null;
  const prev = prevNode?.type === schema.nodes.paragraph ? numOf(doc, prevNode.attrs) : null;
  const prevLvl = prev && levelOf(doc, prev);
  let id;
  if (prev && kindOf(doc, prev) === kind && prevLvl && (kind === "bullet" ? prevLvl.text === spec : prevLvl.fmt === spec.fmt && prevLvl.text === spec.text)) id = prev.id;
  else {
    const levels = kind === "bullet" ? bulletLevels(spec) : numberLevels(spec);
    levels[0].start = start;
    const made = newList(doc, levels);
    tr.setDocAttribute("numbering", made.numbering);
    id = made.id;
  }
  const lp = listParagraphStyle(tr);
  const a = para.attrs;
  const style = lp && (!a.style || a.style === defaultId(doc)) ? lp : a.style;
  tr.setNodeMarkup($from.before(), null, { ...a, style, num: { id, lvl: 0 }, indent: null, first: null });
  log.debug(`automatic list (${kind})`);
  v.dispatch(tr.scrollIntoView());
  return true;
}

/* ---------- styles (PAG-STY-004) ---------- */

/** Applies a style (an entry of allStyles): paragraph styles to the paragraphs, character
 *  styles to the selection (or the word at the cursor). */
export function applyStyle(ref) {
  const { state } = view;
  const tr = state.tr;
  const e = ensureStyle(state.doc, ref);
  if (e.styles) tr.setDocAttribute("styles", e.styles);
  const st = styleById(tr.doc, e.id) ?? ref;
  const sel = state.selection;
  if (st.type === "character") {
    let { from, to } = sel;
    if (from === to) ({ from, to } = wordRange(state));
    if (from < to) tr.addMark(from, to, schema.marks.cstyle.create({ id: e.id }));
    else tr.addStoredMark(schema.marks.cstyle.create({ id: e.id }));
  } else {
    // A linked style on part of one paragraph acts as its character style (PAG-STY-001)
    const partial = !sel.empty && sel.$from.sameParent(sel.$to) && !(sel.$from.parentOffset === 0 && sel.$to.parentOffset === sel.$to.parent.content.size);
    const linked = st.link ? styleById(tr.doc, st.link) : null;
    if (partial && linked?.type === "character") tr.addMark(sel.from, sel.to, schema.marks.cstyle.create({ id: linked.id }));
    else {
      const def = defaultId(tr.doc);
      for (const p of paragraphsOf(state)) if (p.node.type === schema.nodes.paragraph) tr.setNodeMarkup(p.pos, null, { ...p.node.attrs, style: e.id === def ? null : e.id });
    }
  }
  log.debug(`style ${e.id}`);
  view.dispatch(closeHistory(tr).scrollIntoView());
  view.focus();
  return true;
}

/** Applies a built-in style by its name ("heading 1"): Ctrl+Alt+1… and Ctrl+Shift+N. */
export function applyNamed(name) {
  const ref = allStyles(view.state.doc).find((st) => st.name.toLowerCase() === name);
  return ref ? applyStyle(ref) : false;
}

/** A change made by `fn(tr, doc)` as one undo step (style definitions and their use). */
export function change(fn, label) {
  const tr = view.state.tr;
  fn(tr, view.state.doc);
  if (!tr.docChanged) return false;
  log.debug(label);
  view.dispatch(closeHistory(tr).scrollIntoView());
  view.focus();
  return true;
}
export { paragraphsOf, runContexts, wordRange, PARA_FORMAT };

/* ---------- keyboard ---------- */

/**
 * Enter: a new paragraph with the same paragraph formatting. A section break kept from the
 * file stays with the second part (it belongs to the paragraph mark, which ends that part).
 */
function enter(state, dispatch) {
  const { $from, empty } = state.selection;
  const doc = state.doc;
  // Enter on an empty list item: one level up, and at the first level the list ends (PAG-LST-001)
  const item = empty && $from.parent.type === schema.nodes.paragraph && !$from.parent.content.size && numOf(doc, $from.parent.attrs);
  if (item) {
    const a = $from.parent.attrs;
    const attrs = item.lvl > 0 ? { ...a, num: { id: item.id, lvl: item.lvl - 1 }, indent: null, first: null } : withoutList(doc, a);
    dispatch?.(closeHistory(state.tr.setNodeMarkup($from.before(), null, attrs)).scrollIntoView());
    log.debug(item.lvl > 0 ? "empty list item one level up" : "list ended by an empty item");
    return true;
  }
  // At the end of a paragraph the new one takes the style's "following paragraph" style (PAG-STY-004)
  const split = (node, atEnd) => {
    if (atEnd && node.type === schema.nodes.paragraph) {
      const own = paragraphStyleId(doc, node.attrs);
      const next = styleById(doc, own)?.next;
      if (next && next !== own && styleById(doc, next)) return { type: node.type, attrs: { style: next === defaultId(doc) ? null : next } };
    }
    return { type: node.type, attrs: node.attrs };
  };
  return splitBlockAs(split)(state, dispatch && ((tr) => {
    const $pos = tr.selection.$from;
    if ($pos.depth === 1 && $pos.index(0) > 0) {
      const before = tr.doc.child($pos.index(0) - 1);
      if (before.attrs.sect) {
        let pos = 0;
        for (let i = 0; i < $pos.index(0) - 1; i++) pos += tr.doc.child(i).nodeSize;
        tr.setNodeMarkup(pos, null, { ...before.attrs, sect: null });
      }
    }
    dispatch(tr.scrollIntoView());
  }));
}

const insertBreak = (state, dispatch) => {
  dispatch?.(state.tr.replaceSelectionWith(schema.nodes.hard_break.create()).scrollIntoView());
  return true;
};
/** Ctrl+Enter, Ctrl+Shift+Enter: a page or column break (PAG-LAY-002). */
export const insertPageBreak = (kind) => (state, dispatch) => {
  const st = state ?? view.state;
  const tr = st.tr.replaceSelectionWith(schema.nodes.page_break.create({ kind }), false);
  (dispatch ?? view.dispatch.bind(view))(closeHistory(tr).scrollIntoView());
  log.debug(`${kind} break inserted`);
  if (!dispatch) view.focus();
  return true;
};
const insertText = (text) => (state, dispatch) => {
  dispatch?.(state.tr.insertText(text).scrollIntoView());
  return true;
};

/** Ctrl+Up / Ctrl+Down: start of this or the previous paragraph, start of the next (PAG-TXT-002). */
const byParagraph = (dir, extend) => (state, dispatch) => {
  const { $head } = state.selection;
  let target;
  if (dir < 0) {
    const start = $head.start($head.depth);
    if ($head.pos > start) target = start;
    else {
      const before = Selection.findFrom(state.doc.resolve(Math.max(0, $head.before($head.depth))), -1, true);
      target = before ? before.$head.start(before.$head.depth) : start;
    }
  } else {
    const after = Selection.findFrom(state.doc.resolve(Math.min(state.doc.content.size, $head.after($head.depth))), 1, true);
    target = after ? after.$head.pos : $head.end($head.depth);
  }
  const anchor = extend ? state.selection.anchor : target;
  dispatch?.(state.tr.setSelection(TextSelection.create(state.doc, anchor, target)).scrollIntoView());
  return true;
};

/** Shortcuts of PAG-KEY-005..008 that use characters (they depend on the keyboard layout). */
function onKeyDown(v, e) {
  if (!(e.ctrlKey || e.metaKey) || e.altKey) return false;
  const k = e.key;
  let done = true;
  if (k === ">" || (e.shiftKey && e.code === "Period")) stepSize(1);
  else if (k === "<" || (e.shiftKey && e.code === "Comma")) stepSize(-1);
  else if (k === "]") stepSize(1, true);
  else if (k === "[") stepSize(-1, true);
  else if (k === "+" || (e.shiftKey && e.code === "Equal")) toggleScript("super");
  else if (k === "=" || k === "_") toggleScript("sub");
  else if (e.shiftKey && e.code === "Digit8") toggleMarks();
  else if (e.shiftKey && e.code === "KeyD") toggleUnderline("double");
  else if (e.shiftKey && e.code === "KeyW") toggleUnderline("words");
  else if (!e.shiftKey && e.code === "Space") clearFormatting();
  else if (e.shiftKey && e.code === "Space") insertText(" ")(v.state, v.dispatch);
  else done = false;
  if (done) e.preventDefault();
  return done;
}

/** Tab / Shift+Tab at the start of a list item (or on several items) change its level. */
const listKey = (delta) => (state) => {
  if (!allInList(state)) return false;
  const { $from, empty, $to } = state.selection;
  if (empty && $from.parentOffset !== 0) return false;
  if (!empty && $from.sameParent($to) && $from.parentOffset !== 0) return false;
  return setListLevel(delta);
};

/** Backspace at the start of a list item removes its number; the text stays where it was. */
function listBackspace(state, dispatch) {
  const { $from, empty } = state.selection;
  if (!empty || $from.parentOffset !== 0 || $from.parent.type !== schema.nodes.paragraph) return false;
  const num = numOf(state.doc, $from.parent.attrs);
  if (!num) return false;
  const lvl = levelOf(state.doc, num);
  const a = $from.parent.attrs;
  dispatch?.(state.tr.setNodeMarkup($from.before(), null, { ...withoutList(state.doc, a), indent: a.indent ?? lvl?.indent ?? null, first: 0 }));
  log.debug("list number removed");
  return true;
}

function buildKeymap() {
  return {
    "Mod-z": undo,
    "Mod-y": redo,
    "Shift-Mod-z": redo,
    "Mod-b": () => toggle("bold"),
    "Mod-i": () => toggle("italic"),
    "Mod-u": () => toggleUnderline("single"),
    "Mod-l": () => align("left"),
    "Mod-e": () => align("center"),
    "Mod-r": () => align("right"),
    "Mod-j": () => align("justify"),
    "Mod-m": () => indent(1),
    "Shift-Mod-m": () => indent(-1),
    Enter: enter,
    "Shift-Enter": insertBreak,
    "Mod-Enter": insertPageBreak("page"),
    "Shift-Mod-Enter": insertPageBreak("column"),
    "Mod-p": open("print"),
    "Mod-Alt-p": open("printLayout"),
    "Mod-Alt-n": open("draft"),
    Tab: (state, dispatch) => listKey(1)(state, dispatch) || insertText("\t")(state, dispatch),
    "Shift-Tab": (state, dispatch) => listKey(-1)(state, dispatch) || true,
    Backspace: listBackspace,
    "Shift-Mod-n": () => applyNamed("normal"),
    "Mod-Alt-1": () => applyNamed("heading 1"),
    "Mod-Alt-2": () => applyNamed("heading 2"),
    "Mod-Alt-3": () => applyNamed("heading 3"),
    "Shift-Mod-s": open("applyStyles"),
    "Shift-Mod-Alt-s": open("stylesPane"),
    "Shift-Mod-l": () => toggleList("bullet"),
    "Shift-Mod-v": pastePlainKey,
    "Mod-ArrowUp": byParagraph(-1, false),
    "Mod-ArrowDown": byParagraph(1, false),
    "Shift-Mod-ArrowUp": byParagraph(-1, true),
    "Shift-Mod-ArrowDown": byParagraph(1, true),
    "Mod-a": selectAll,
    "Mod-1": () => lineSpacing(1),
    "Mod-2": () => lineSpacing(2),
    "Mod-5": () => lineSpacing(1.5),
    "Mod-t": () => hanging(1),
    "Shift-Mod-t": () => hanging(-1),
    "Mod-q": clearParagraph,
    "Mod-d": open("font"),
    "Shift-Mod-f": open("font"),
    "Shift-Mod-k": () => toggle("smallcaps"),
    "Shift-Mod-a": () => toggle("caps"),
    "Shift-Mod-h": () => toggle("hidden"),
    "Mod-Alt-c": copyFormat,
    "Mod-Alt-v": pasteFormat,
    Escape: () => {
      if (!painter) return false;
      stopPainter();
      return true;
    },
  };
}

/* ---------- formatting marks (PAG-TXT-003) and placeholder ---------- */

const marksKey = new PluginKey("marks");
let showMarks = false;

function markDecorations(doc) {
  const decos = [];
  doc.descendants((node, pos) => {
    if (node.type === schema.nodes.paragraph) {
      decos.push(Decoration.widget(pos + node.nodeSize - 1, pilcrow, { side: 1, key: "p", ignoreSelection: true }));
      return true;
    }
    if (node.type === schema.nodes.hard_break) {
      decos.push(Decoration.widget(pos, () => mark("↵", "pm-mark"), { side: -1, key: "br", ignoreSelection: true }));
      return false;
    }
    if (node.isText) {
      const re = /[ \t ]/g;
      for (let m; (m = re.exec(node.text)); ) {
        const cls = m[0] === " " ? "pm-space" : m[0] === "\t" ? "pm-tab" : "pm-nbsp";
        decos.push(Decoration.inline(pos + m.index, pos + m.index + 1, { class: cls }));
      }
    }
    return false;
  });
  return DecorationSet.create(doc, decos);
}
function mark(text, cls) {
  const s = document.createElement("span");
  s.className = cls;
  s.textContent = text;
  s.contentEditable = "false";
  return s;
}
const pilcrow = () => mark("¶", "pm-mark pm-pilcrow");

const marksPlugin = new Plugin({
  key: marksKey,
  state: {
    init: () => DecorationSet.empty,
    apply(tr, set, _old, state) {
      const flip = tr.getMeta(marksKey);
      if (flip !== undefined || (showMarks && tr.docChanged)) return showMarks ? markDecorations(state.doc) : DecorationSet.empty;
      return set;
    },
  },
  props: {
    decorations: (state) => marksKey.getState(state),
  },
});

export const marksShown = () => showMarks;
export function toggleMarks() {
  showMarks = !showMarks;
  log.debug(`formatting marks ${showMarks ? "shown" : "hidden"}`);
  view.dispatch(view.state.tr.setMeta(marksKey, showMarks).setMeta("addToHistory", false));
  relayout(true); // breaks drawn as lines take room
  return true;
}

const placeholderPlugin = new Plugin({
  props: {
    decorations(state) {
      const d = state.doc;
      if (d.childCount !== 1 || d.firstChild.content.size || d.firstChild.type !== schema.nodes.paragraph) return null;
      return DecorationSet.create(d, [Decoration.node(0, d.firstChild.nodeSize, { class: "pm-empty", "data-placeholder": t("scribe.placeholder") })]);
    },
  },
});

/* ---------- the core's copy ---------- */

let syncTimer = null;
let version = 0; // edits made in the page (the core uses it to tell saved from changed)
let reported = 0; // edit number the core has last heard about
function sendSync() {
  clearTimeout(syncTimer);
  reported = version;
  backend.scribeSync(JSON.stringify(mainView.state.doc.toJSON()), version).catch(() => {});
}
function scheduleSync() {
  version += 1;
  // The first change after a save or an open goes at once: the window must know it has
  // unsaved changes; the next ones are grouped.
  if (!dirtyKnown) {
    dirtyKnown = true;
    sendSync();
    return;
  }
  clearTimeout(syncTimer);
  syncTimer = setTimeout(sendSync, 600);
}
let dirtyKnown = false;
/** After a save: the core knows the document up to this edit. */
export function markSaved() {
  dirtyKnown = false;
}
export const getVersion = () => version;
export const getDocJSON = () => JSON.stringify(mainView.state.doc.toJSON());

const beforeLoad = [];
/** Runs before another document is shown (a header or footer being edited closes). */
export const onBeforeLoad = (fn) => beforeLoad.push(fn);

/** Shows another document (a file opened in this window): a fresh history. */
export function loadDoc(json) {
  const doc = PMNode.fromJSON(schema, typeof json === "string" ? JSON.parse(json) : json);
  for (const fn of beforeLoad) fn();
  view = mainView;
  view.updateState(createState(doc));
  if (showMarks) view.dispatch(view.state.tr.setMeta(marksKey, true).setMeta("addToHistory", false));
  dirtyKnown = false;
  reported = version;
  view.focus();
  for (const fn of listeners) fn(view.state, false);
}

/** The text's look from the document defaults (font, size, spacing after, line spacing). */
function docStyle(state) {
  return docTextStyle(state.doc.attrs);
}

/* ---------- statistics (PAG-REV-011 basics) ---------- */

/** Words and characters (with and without spaces) of the document or the selection. */
export function stats(state = view.state) {
  const sel = state.selection;
  const text = sel.empty ? state.doc.textBetween(0, state.doc.content.size, "\n", " ") : state.doc.textBetween(sel.from, sel.to, "\n", " ");
  const words = (text.match(/[^\s ]+/g) || []).length;
  return { words, chars: text.replace(/\n/g, "").length, selection: !sel.empty };
}

/* ---------- start ---------- */

/** What a header or footer editor needs: history, the keys, lists and tab stops. */
export function editingPlugins() {
  return [linksPlugin(), fieldsPlugin(), history({ newGroupDelay: 600 }), keymap(tableKeys()), keymap(buildKeymap()), keymap(baseKeymap), ...tablePlugins(), imagesPlugin(), listsPlugin(), tabsPlugin()];
}

function createState(doc) {
  return EditorState.create({
    schema,
    doc,
    plugins: [
      linksPlugin(),
      fieldsPlugin(),
      history({ newGroupDelay: 600 }),
      keymap(tableKeys()),
      keymap(buildKeymap()),
      keymap(baseKeymap),
      ...tablePlugins(),
      imagesPlugin(),
      findPlugin(),
      tocPlugin(),
      notesPlugin(),
      dropCursor({ color: "#2f6fae", width: 2 }),
      marksPlugin,
      placeholderPlugin,
      stylesPlugin(),
      listsPlugin(),
      tabsPlugin(),
      layoutPlugin(),
      sectionsPlugin(),
    ],
  });
}

export async function initDoc(mount, edited) {
  onEdited = edited;
  let doc;
  const saved = await backend.scribeRestore().catch(() => null);
  if (saved) {
    try {
      doc = PMNode.fromJSON(schema, JSON.parse(saved));
    } catch (e) {
      log.error(`restored copy unreadable, starting empty: ${e}`);
    }
  }
  view = new EditorView(mount, {
    state: createState(doc),
    attributes: (state) => ({
      class: `scribe-text${showMarks ? " show-marks" : ""}${painter ? " painting" : ""}`,
      spellcheck: "true",
      "aria-label": t("scribe.aria"),
      style: docStyle(state),
    }),
    handleDOMEvents: {
      // (links: links.js, which also keeps them from navigating the window)
      // Format Painter: applied when the mouse is released (after the selection is made)
      mouseup: () => {
        if (painter) setTimeout(paintNow, 30);
        return false;
      },
    },
    handleKeyDown: onKeyDown,
    handleTextInput: autoList,
    handlePaste(v, e, slice) {
      if (!plainPaste) return false;
      plainPaste = false;
      const text = e.clipboardData?.getData("text/plain") ?? slice.content.textBetween(0, slice.content.size, "\n");
      v.dispatch(v.state.tr.replaceSelection(textSlice(text, v.state)).scrollIntoView());
      log.debug("paste: text only");
      return true;
    },
    clipboardTextParser: (text, _$ctx, _plain, v) => textSlice(text, v.state),
    dispatchTransaction(tr) {
      const state = mainView.state.apply(tr);
      mainView.updateState(state);
      if (tr.docChanged) {
        scheduleSync();
        onEdited();
      }
      for (const fn of listeners) fn(state, tr.docChanged);
    },
  });
  mainView = view;
  setTableView(() => view);
  setImageView(() => view);
  setFocusHome(() => view.focus());
  if (saved) log.info("document restored from the core's copy");
  view.focus();
  for (const fn of listeners) fn(view.state, false);
  return view;
}
