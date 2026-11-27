// Anacleth Scribe: fields (stage 7h, PAG-REF-001). A field keeps its instruction and its last
// result (the `field` node); the page layout fills PAGE, NUMPAGES and SECTIONPAGES as it goes,
// the others are worked out on F9 (Update Field) from the document as it is:
// DATE, TIME (and their \@ picture), PAGEREF and REF (bookmarks), SEQ (numbering), NUMWORDS,
// NUMCHARS, NUMPAGES, FILENAME, plus the \* and \# formats. Fields Scribe cannot work out
// keep the result they have (as the reference does). A locked field is never updated.
import { NodeSelection, Plugin, PluginKey } from "../../vendor/prosemirror-state/index.js";
import { language, t } from "../i18n.js";
import { logger } from "../log.js";
import { formatNumber } from "./lists.js";

const log = logger("scribe-fields");
const key = new PluginKey("fields");

let viewOf = () => null;
let ctx = { notice: () => {}, fileName: () => null, pageOfPos: () => 0, pageLabel: (n) => String(n), pages: () => 1 };
export function setFieldsContext(getView, c) {
  viewOf = getView;
  ctx = { ...ctx, ...c };
}

/* ---------- reading an instruction ---------- */

/** Splits a field instruction into words, quoted strings kept together. */
export function tokens(instr) {
  const out = [];
  const re = /"((?:[^"\\]|\\.)*)"|(\S+)/g;
  for (let m = re.exec(instr); m; m = re.exec(instr)) out.push(m[1] !== undefined ? { q: m[1].replace(/\\(.)/g, "$1") } : { w: m[2] });
  return out;
}

/** {name, args (plain words), switches {"\\@": "…", "\\*": ["Upper", …], "\\h": true}} */
export function parseInstr(instr) {
  const tk = tokens(instr.trim());
  const name = (tk[0]?.w ?? "").toUpperCase();
  const args = [];
  const sw = {};
  for (let i = 1; i < tk.length; i++) {
    const x = tk[i];
    if (x.w && /^\\[*@#a-z!]$/i.test(x.w)) {
      const s = x.w.length === 2 ? x.w : x.w.slice(0, 2);
      const next = tk[i + 1];
      const takesArg = ["\\@", "\\*", "\\#", "\\r", "\\s", "\\c", "\\l", "\\o"].includes(s);
      if (takesArg && next && !(next.w && /^\\/.test(next.w))) {
        const v = next.q ?? next.w;
        if (s === "\\*") (sw[s] ??= []).push(v);
        else sw[s] = v;
        i++;
      } else sw[s] = true;
    } else args.push(x.q ?? x.w);
  }
  return { name, args, sw };
}

/* ---------- formats ---------- */

const MONTHS = { it: ["gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre", "ottobre", "novembre", "dicembre"], en: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"] };
const DAYS = { it: ["domenica", "lunedì", "martedì", "mercoledì", "giovedì", "venerdì", "sabato"], en: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"] };
const lang = () => (language() === "en" ? "en" : "it");

/** A date-time picture (\@): d dd ddd dddd M MM MMM MMMM yy yyyy H HH h hh m mm s ss am/pm 'text'. */
export function formatDate(date, picture) {
  const L = lang();
  const pad = (n, k = 2) => String(n).padStart(k, "0");
  let out = "";
  const p = picture;
  for (let i = 0; i < p.length; ) {
    if (p[i] === "'") {
      const j = p.indexOf("'", i + 1);
      out += p.slice(i + 1, j < 0 ? p.length : j);
      i = j < 0 ? p.length : j + 1;
      continue;
    }
    const run = (c) => {
      let j = i;
      while (p[j] === c) j++;
      return j - i;
    };
    const c = p[i];
    if (/am\/pm/i.test(p.slice(i, i + 5))) {
      const pm = date.getHours() >= 12;
      out += p.slice(i, i + 5) === "AM/PM" ? (pm ? "PM" : "AM") : pm ? "pm" : "am";
      i += 5;
      continue;
    }
    const n = run(c);
    if (c === "d") out += n === 1 ? date.getDate() : n === 2 ? pad(date.getDate()) : n === 3 ? DAYS[L][date.getDay()].slice(0, 3) : DAYS[L][date.getDay()];
    else if (c === "M") out += n === 1 ? date.getMonth() + 1 : n === 2 ? pad(date.getMonth() + 1) : n === 3 ? MONTHS[L][date.getMonth()].slice(0, 3) : MONTHS[L][date.getMonth()];
    else if (c === "y") out += n <= 2 ? pad(date.getFullYear() % 100) : date.getFullYear();
    else if (c === "H") out += n === 1 ? date.getHours() : pad(date.getHours());
    else if (c === "h") out += n === 1 ? date.getHours() % 12 || 12 : pad(date.getHours() % 12 || 12);
    else if (c === "m") out += n === 1 ? date.getMinutes() : pad(date.getMinutes());
    else if (c === "s") out += n === 1 ? date.getSeconds() : pad(date.getSeconds());
    else out += c.repeat(n);
    i += n;
  }
  return out;
}

/** Date pictures offered by Insert › Date and Time (the language's usual ones). */
export function datePictures() {
  return lang() === "en"
    ? ["M/d/yyyy", "dddd, MMMM d, yyyy", "MMMM d, yyyy", "M/d/yy", "yyyy-MM-dd", "d-MMM-yy", "M.d.yyyy", "MMM. d, yy", "d MMMM yyyy", "MMMM yy", "MMM-yy", "M/d/yyyy h:mm am/pm", "h:mm am/pm", "h:mm:ss am/pm", "HH:mm", "HH:mm:ss"]
    : ["dd/MM/yyyy", "dddd d MMMM yyyy", "d MMMM yyyy", "dd/MM/yy", "yyyy-MM-dd", "d-MMM-yy", "dd.MM.yyyy", "d MMM. yy", "MMMM yy", "MMM-yy", "dd/MM/yyyy HH:mm", "dd/MM/yyyy HH:mm:ss", "HH:mm", "HH:mm:ss"];
}

const ROMAN = (n) => formatNumber(n, "upperRoman");
/** \* formats (Upper, Lower, Caps, FirstCap, Arabic, roman, ROMAN, alphabetic, ALPHABETIC, Ordinal). */
function applyStar(text, formats) {
  let out = text;
  for (const f of formats ?? []) {
    const n = Number(out);
    switch (f) {
      case "Upper": out = out.toUpperCase(); break;
      case "Lower": out = out.toLowerCase(); break;
      case "Caps": out = out.replace(/\p{L}+/gu, (w) => w[0].toUpperCase() + w.slice(1).toLowerCase()); break;
      case "FirstCap": out = out.charAt(0).toUpperCase() + out.slice(1); break;
      case "Arabic": if (Number.isFinite(n)) out = String(n); break;
      case "roman": if (n > 0) out = ROMAN(n).toLowerCase(); break;
      case "ROMAN": if (n > 0) out = ROMAN(n); break;
      case "alphabetic": if (n > 0) out = formatNumber(n, "lowerLetter"); break;
      case "ALPHABETIC": if (n > 0) out = formatNumber(n, "upperLetter"); break;
      case "Ordinal": if (n > 0) out = lang() === "en" ? `${n}${["th", "st", "nd", "rd"][(n % 100) - 20 * Math.floor((n % 100) / 20)] ?? "th"}` : `${n}°`; break;
      default: break; // MERGEFORMAT, CHARFORMAT and others: nothing to do on the text
    }
  }
  return out;
}

/** \# numeric picture: 0, #, separators (the language's), decimals. */
function applyNumber(text, picture) {
  const n = Number(String(text).replace(",", "."));
  if (!picture || !Number.isFinite(n)) return text;
  const m = /([#0,.]+)/.exec(picture);
  if (!m) return text;
  const pic = m[1];
  const dec = (pic.split(".")[1] ?? "").length;
  const group = pic.includes(",");
  const s = n.toLocaleString(lang() === "en" ? "en-US" : "it-IT", { minimumFractionDigits: dec, maximumFractionDigits: dec, useGrouping: group });
  return picture.replace(pic, s);
}

/* ---------- working fields out ---------- */

const NAMES_LIVE = ["PAGE", "NUMPAGES", "SECTIONPAGES"];
/** Fields Scribe can work out (the Field dialog lists them). */
export const UPDATABLE = ["DATE", "TIME", "PAGE", "NUMPAGES", "SECTIONPAGES", "PAGEREF", "REF", "SEQ", "NUMWORDS", "NUMCHARS", "FILENAME", "CREATEDATE", "SAVEDATE", "PRINTDATE"];

/** The bookmark with this name: {from, to} or null. */
function bookmark(doc, name) {
  let start = null;
  let id = null;
  let end = null;
  doc.descendants((n, pos) => {
    if (n.type.name !== "opaque" || n.attrs.kind !== "bookmark") return;
    const x = n.attrs.xml || "";
    if (start === null && x.includes("bookmarkStart") && new RegExp(`w:name="${name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}"`).test(x)) {
      start = pos;
      id = /w:id="([^"]*)"/.exec(x)?.[1];
    } else if (start !== null && end === null && x.includes("bookmarkEnd") && /w:id="([^"]*)"/.exec(x)?.[1] === id) end = pos;
  });
  return start === null ? null : { from: start, to: end ?? start };
}

/**
 * The result of a field now, or null when Scribe cannot work it out. `pos` is where the
 * field is (SEQ counts the ones before it).
 */
export function evaluate(instr, doc, pos, seq = null) {
  const { name, args, sw } = parseInstr(instr);
  const now = new Date();
  let out = null;
  switch (name) {
    case "DATE":
      out = formatDate(now, sw["\\@"] ?? (lang() === "en" ? "M/d/yyyy" : "dd/MM/yyyy"));
      break;
    case "TIME":
      out = formatDate(now, sw["\\@"] ?? "HH:mm");
      break;
    case "PAGE":
      out = ctx.pageLabel(ctx.pageOfPos(pos) + 1, null);
      break;
    case "NUMPAGES":
      out = String(ctx.pages());
      break;
    case "SECTIONPAGES":
      out = String(ctx.pages());
      break;
    case "NUMWORDS":
      out = String((doc.textBetween(0, doc.content.size, " ", " ").match(/[^\s ]+/g) ?? []).length);
      break;
    case "NUMCHARS":
      out = String(doc.textBetween(0, doc.content.size, "", "").replace(/\s/g, "").length);
      break;
    case "FILENAME": {
      const f = ctx.fileName();
      if (f) out = sw["\\p"] ? f.path ?? f.name : f.name;
      break;
    }
    case "PAGEREF": {
      const b = bookmark(doc, args[0] ?? "");
      out = b ? ctx.pageLabel(ctx.pageOfPos(b.from) + 1, null) : t("scribe.field.noBookmark");
      break;
    }
    case "REF": {
      const b = bookmark(doc, args[0] ?? "");
      out = b ? doc.textBetween(b.from, b.to, " ", "") : t("scribe.field.noBookmark");
      break;
    }
    case "SEQ": {
      const id = (args[0] ?? "").toUpperCase();
      if (seq) {
        const c = seq.get(id) ?? 0;
        if (sw["\\r"] !== undefined) seq.set(id, Number(sw["\\r"]) || 0);
        else if (!sw["\\c"]) seq.set(id, c + 1);
        out = sw["\\h"] ? "" : String(seq.get(id));
      }
      break;
    }
    default:
      out = null;
  }
  if (out === null) return null;
  if (sw["\\#"]) out = applyNumber(out, sw["\\#"]);
  if (sw["\\*"]) out = applyStar(out, sw["\\*"]);
  return out;
}

/** Fields in [from, to] (or all): [{pos, node}]. */
function fieldsIn(doc, from = 0, to = doc.content.size) {
  const out = [];
  doc.nodesBetween(from, to, (n, pos) => {
    if (n.type.name === "field") out.push({ pos, node: n });
  });
  return out;
}

/**
 * Update Field (F9): the selected fields (the one at the cursor), or all with `all`. One undo
 * step. Returns how many could not be worked out.
 */
export function updateFields(all = false, view = viewOf()) {
  const st = view.state;
  const sel = st.selection;
  let list = all ? fieldsIn(st.doc) : fieldsIn(st.doc, sel.from, Math.max(sel.to, sel.from + 1));
  if (!list.length && sel.empty) {
    const before = sel.$from.nodeBefore;
    if (before?.type.name === "field") list = [{ pos: sel.from - before.nodeSize, node: before }];
  }
  if (!list.length) return 0;
  // SEQ counts from the start of the document
  const seq = new Map();
  const results = new Map();
  for (const f of fieldsIn(st.doc)) {
    if (parseInstr(f.node.attrs.instr).name === "SEQ") results.set(f.pos, evaluate(f.node.attrs.instr, st.doc, f.pos, seq));
  }
  const tr = st.tr;
  let failed = 0;
  let locked = 0;
  for (const f of list) {
    if (f.node.attrs.lock) {
      locked++;
      continue;
    }
    const name = parseInstr(f.node.attrs.instr).name;
    const r = results.has(f.pos) ? results.get(f.pos) : evaluate(f.node.attrs.instr, st.doc, f.pos);
    if (r === null) {
      failed++;
      continue;
    }
    if (r !== f.node.attrs.result && !NAMES_LIVE.includes(name)) tr.setNodeMarkup(f.pos, null, { ...f.node.attrs, result: r });
  }
  if (tr.docChanged) view.dispatch(tr);
  const n = list.length;
  ctx.notice(failed ? t("scribe.field.cannot", { n: failed }) : locked && locked === n ? t("scribe.field.locked") : t(n === 1 ? "scribe.field.updated.one" : "scribe.field.updated", { n: n - failed - locked }));
  log.debug(`fields updated: ${n - failed - locked}, not updatable ${failed}, locked ${locked}`);
  return failed;
}

/** Inserts a field (worked out at once when Scribe can). */
/** A field's result where it is: a SEQ counts the ones of its kind before it. */
export function evaluateAt(instr, doc, pos) {
  if (parseInstr(instr).name !== "SEQ") return evaluate(instr, doc, pos);
  const seq = new Map();
  for (const f of fieldsIn(doc, 0, pos)) if (f.pos < pos && parseInstr(f.node.attrs.instr).name === "SEQ") evaluate(f.node.attrs.instr, doc, f.pos, seq);
  return evaluate(instr, doc, pos, seq);
}

export function insertField(instr, view = viewOf(), asText = false) {
  const st = view.state;
  const r = evaluateAt(instr, st.doc, st.selection.from) ?? "";
  const marks = st.storedMarks ?? st.selection.$from.marks();
  const node = asText ? st.schema.text(r || " ", marks) : st.schema.nodes.field.create({ instr: ` ${instr.trim()} `, result: r, lock: false }, null, marks);
  view.dispatch(st.tr.replaceSelectionWith(node, true).scrollIntoView());
  view.focus();
  log.info(`field inserted: ${instr.trim().split(/\s+/)[0]}`);
}

/** Field codes shown instead of results (Alt+F9, Shift+F9). */
let codes = false;
export const codesShown = () => codes;
export function toggleCodes(view = viewOf()) {
  codes = !codes;
  view.dispatch(view.state.tr.setMeta(key, codes).setMeta("addToHistory", false));
}

/** Lock (Ctrl+F11) or unlock (Ctrl+Shift+F11) the selected fields. */
export function lockFields(lock, view = viewOf()) {
  const { from, to } = view.state.selection;
  const tr = view.state.tr;
  for (const f of fieldsIn(view.state.doc, from, Math.max(to, from + 1))) tr.setNodeMarkup(f.pos, null, { ...f.node.attrs, lock });
  if (tr.docChanged) view.dispatch(tr);
  ctx.notice(t(lock ? "scribe.field.lockedNow" : "scribe.field.unlockedNow"));
}

/** Unlink (Ctrl+Shift+F9): the selected fields become their result as plain text. */
export function unlinkFields(view = viewOf()) {
  const { from, to } = view.state.selection;
  const list = fieldsIn(view.state.doc, from, Math.max(to, from + 1)).reverse();
  if (!list.length) return;
  const tr = view.state.tr;
  for (const f of list) {
    const r = f.node.attrs.result;
    if (r) tr.replaceWith(f.pos, f.pos + 1, view.state.schema.text(r, f.node.marks));
    else tr.delete(f.pos, f.pos + 1);
  }
  view.dispatch(tr);
}

/** Next (F11) or previous (Shift+F11) field: selects it. */
export function nextField(dir, view = viewOf()) {
  const st = view.state;
  const all = fieldsIn(st.doc);
  if (!all.length) return;
  const from = st.selection.from;
  const f = dir > 0 ? all.find((x) => x.pos > from) ?? all[0] : [...all].reverse().find((x) => x.pos < from) ?? all[all.length - 1];
  view.dispatch(st.tr.setSelection(NodeSelection.create(st.doc, f.pos)).scrollIntoView());
}

/** The field at the cursor (selected, or just before it). */
export function fieldAt(state) {
  const sel = state.selection;
  if (sel instanceof NodeSelection && sel.node.type.name === "field") return { pos: sel.from, node: sel.node };
  const before = sel.empty ? sel.$from.nodeBefore : null;
  return before?.type.name === "field" ? { pos: sel.from - 1, node: before } : null;
}

/** Changes a field's instruction (Edit Field) and works it out again. */
export function setInstr(pos, instr, view = viewOf()) {
  const st = view.state;
  const node = st.doc.nodeAt(pos);
  if (node?.type.name !== "field") return;
  const r = evaluateAt(instr, st.doc, pos);
  view.dispatch(st.tr.setNodeMarkup(pos, null, { ...node.attrs, instr: ` ${instr.trim()} `, result: r ?? node.attrs.result }));
  view.focus();
}

/* ---------- keys ---------- */

export function fieldsPlugin() {
  return new Plugin({
    key,
    props: {
      attributes: () => (codes ? { class: "show-codes" } : {}),
      handleKeyDown(view, e) {
        const k = e.key;
        const mod = e.ctrlKey || e.metaKey;
        if (k === "F9" && !mod && !e.shiftKey && !e.altKey) {
          const sel = view.state.selection;
          updateFields(sel.from === 0 && sel.to === view.state.doc.content.size || sel.constructor.name === "AllSelection", view);
          return true;
        }
        if (k === "F9" && (e.altKey || (e.shiftKey && !mod))) {
          toggleCodes(view);
          return true;
        }
        if (k === "F9" && mod && e.shiftKey) {
          unlinkFields(view);
          return true;
        }
        if (k === "F11" && mod) {
          lockFields(!e.shiftKey, view);
          return true;
        }
        if (k === "F11" && !mod && !e.altKey) {
          nextField(e.shiftKey ? -1 : 1, view);
          return true;
        }
        if (e.altKey && e.shiftKey && !mod && (e.code === "KeyD" || e.code === "KeyT" || e.code === "KeyP")) {
          insertField(e.code === "KeyD" ? `DATE \\@ "${datePictures()[0]}"` : e.code === "KeyT" ? 'TIME \\@ "HH:mm"' : "PAGE", view);
          return true;
        }
        return false;
      },
    },
  });
}
