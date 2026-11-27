// Anacleth Scribe: footnotes and endnotes (stage 7h, PAG-REF-004).
//
// The notes are in the document's `notes` attribute (files/docx_notes.rs); the text holds
// `note_ref` nodes (numbered here in their order: 1, 2, 3… for footnotes, i, ii, iii… for
// endnotes, or the format chosen in the Footnote and Endnote dialog). Footnotes are drawn at
// the bottom of the page their reference is on (layout.js keeps the room for them); endnotes
// after the last paragraph. A double click on a note (or on its reference) edits it in place,
// as headers and footers are; Escape or a click elsewhere goes back to the text.
import { EditorState, Plugin, PluginKey, TextSelection, NodeSelection } from "../../vendor/prosemirror-state/index.js";
import { EditorView } from "../../vendor/prosemirror-view/index.js";
import { Decoration, DecorationSet } from "../../vendor/prosemirror-view/index.js";
import { DOMSerializer, Node as PMNode } from "../../vendor/prosemirror-model/index.js";
import { closeHistory } from "../../vendor/prosemirror-history/index.js";
import { t } from "../i18n.js";
import { logger } from "../log.js";
import { formatNumber } from "./lists.js";
import { allStyles, ensureStyle } from "./styles.js";

const log = logger("scribe-notes");
const key = new PluginKey("notes");

let ctx = { main: () => null, editingPlugins: () => [], useView: () => {}, notify: () => {}, schedule: () => {}, afterLayout: (fn) => fn(), textStyle: () => "", notice: () => {} };
export function setNotesContext(c) {
  ctx = { ...ctx, ...c };
}

/* ---------- numbers ---------- */

const SYMBOLS = ["*", "†", "‡", "§", "**", "††", "‡‡", "§§"];
export const FORMATS = ["decimal", "lowerLetter", "upperLetter", "lowerRoman", "upperRoman", "chicago"];

/** A note number in a format ("chicago": *, †, ‡, §…). */
export function noteLabel(n, fmt) {
  if (fmt === "chicago") return SYMBOLS[(n - 1) % SYMBOLS.length];
  return formatNumber(n, fmt || "decimal") || String(n);
}

export const propsOf = (doc, kind) => {
  const pr = doc.attrs.notes?.pr?.[kind] ?? {};
  return { fmt: pr.fmt || (kind === "end" ? "lowerRoman" : "decimal"), start: pr.start || 1, restart: pr.restart || "continuous" };
};

/** References in the text, in order: [{pos, kind, id, custom, label}]. */
export function refsOf(doc) {
  const out = [];
  const count = { foot: 0, end: 0 };
  const pr = { foot: propsOf(doc, "foot"), end: propsOf(doc, "end") };
  doc.descendants((n, pos) => {
    if (n.type.name !== "note_ref") return true;
    const kind = n.attrs.kind === "end" ? "end" : "foot";
    const label = n.attrs.custom ? "" : noteLabel(pr[kind].start + count[kind]++, pr[kind].fmt);
    out.push({ pos, kind, id: String(n.attrs.id), custom: n.attrs.custom, label });
    return false;
  });
  return out;
}

/** The label of a note (its first reference's). */
export function labelOf(doc, kind, id) {
  return refsOf(doc).find((r) => r.kind === kind && r.id === String(id))?.label ?? "";
}

/* ---------- the notes' text ---------- */

export const notesOf = (doc) => doc.attrs.notes ?? { foot: {}, end: {}, sep: {}, pr: {} };

const fragments = new Map(); // JSON → fragment
function fragmentOf(schema, content) {
  const k = JSON.stringify(content ?? []);
  let f = fragments.get(k);
  if (!f) {
    try {
      f = PMNode.fromJSON(schema, { type: "doc", content: content?.length ? content : [{ type: "paragraph" }] }).content;
    } catch (e) {
      log.warn(`note unreadable: ${e}`);
      f = PMNode.fromJSON(schema, { type: "doc", content: [{ type: "paragraph" }] }).content;
    }
    if (fragments.size > 500) fragments.clear();
    fragments.set(k, f);
  }
  return f;
}

/** A note as shown (not edited): its paragraphs with its number in the mark. */
export function noteElement(doc, kind, id, label) {
  const box = document.createElement("div");
  box.className = "pm-note scribe-text";
  box.dataset.kind = kind;
  box.dataset.id = String(id);
  const note = notesOf(doc)[kind]?.[id];
  box.append(DOMSerializer.fromSchema(doc.type.schema).serializeFragment(fragmentOf(doc.type.schema, note?.content)));
  for (const m of box.querySelectorAll(".pm-notemark")) m.dataset.n = label;
  return box;
}

/* ---------- inserting ---------- */

function styleIdIn(tr, name) {
  const ref = allStyles(tr.doc).find((s) => s.name.toLowerCase() === name);
  if (!ref) return null;
  const e = ensureStyle(tr.doc, ref);
  if (e.styles) tr.setDocAttribute("styles", e.styles);
  return e.id;
}

function nextId(notes, kind) {
  let max = 0;
  for (const k of Object.keys(notes[kind] ?? {})) max = Math.max(max, Number(k) || 0);
  return String(max + 1);
}

/** Inserts a footnote ("foot") or endnote ("end") at the cursor and opens its text. */
export function insertNote(kind, view = ctx.main()) {
  if (!view) return;
  if (editing) closeNote();
  const st = view.state;
  const tr = st.tr;
  const refStyle = styleIdIn(tr, kind === "end" ? "endnote reference" : "footnote reference");
  const textStyle = styleIdIn(tr, kind === "end" ? "endnote text" : "footnote text");
  const schema = st.schema;
  const cs = refStyle ? [schema.marks.cstyle.create({ id: refStyle })] : [];
  const notes = notesOf(tr.doc);
  const id = nextId(notes, kind);
  const content = [{ type: "paragraph", attrs: { style: textStyle }, content: [{ type: "note_mark", attrs: { kind }, marks: cs.map((m) => m.toJSON()) }, { type: "text", text: " " }] }];
  tr.setDocAttribute("notes", { ...notes, [kind]: { ...(notes[kind] ?? {}), [id]: { content } }, changed: true });
  const at = st.selection.to;
  tr.insert(at, schema.nodes.note_ref.create({ kind, id, custom: false }, null, cs));
  tr.setSelection(TextSelection.create(tr.doc, at + 1));
  view.dispatch(closeHistory(tr).scrollIntoView());
  log.info(`${kind === "end" ? "endnote" : "footnote"} ${id} inserted`);
  // Its text, once the page shows it
  ctx.schedule(true);
  ctx.afterLayout(() => openNote(kind, id, true));
}

/* ---------- editing a note in place ---------- */

let editing = null; // {view, kind, id, holder, timer}

export const editingNote = () => editing;

function commit() {
  if (!editing) return;
  clearTimeout(editing.timer);
  const main = ctx.main();
  const notes = notesOf(main.state.doc);
  const content = editing.view.state.doc.toJSON().content;
  const old = notes[editing.kind]?.[editing.id]?.content;
  if (JSON.stringify(old) === JSON.stringify(content)) return;
  main.dispatch(main.state.tr.setDocAttribute("notes", { ...notes, [editing.kind]: { ...(notes[editing.kind] ?? {}), [editing.id]: { content } }, changed: true }));
}

/** Where a note is shown now (its element on the page, or among the endnotes). */
const noteNodeOnPage = (kind, id) => document.querySelector(`.pm-note[data-kind="${kind}"][data-id="${CSS.escape(String(id))}"]`);

/** Edits a note in place; `atEnd` puts the cursor after its text. */
export function openNote(kind, id, atEnd = false) {
  if (editing?.kind === kind && editing.id === String(id)) return editing.view.focus();
  if (editing) closeNote();
  const main = ctx.main();
  const el = noteNodeOnPage(kind, id);
  if (!main || !el) return;
  const doc = main.state.doc;
  const note = notesOf(doc)[kind]?.[id];
  let ndoc;
  try {
    ndoc = PMNode.fromJSON(doc.type.schema, { type: "doc", attrs: { ...doc.attrs, hf: null, notes: null, sect: null }, content: note?.content?.length ? note.content : [{ type: "paragraph" }] });
  } catch (e) {
    log.error(`note unreadable: ${e}`);
    return;
  }
  const label = labelOf(doc, kind, id);
  const holder = document.createElement("div");
  holder.className = "pm-note pm-note-edit";
  holder.dataset.kind = kind;
  holder.dataset.id = String(id);
  el.replaceWith(holder);
  const marks = new Plugin({
    props: {
      decorations: (state) => {
        const decos = [];
        state.doc.descendants((n, pos) => {
          if (n.type.name === "note_mark") decos.push(Decoration.node(pos, pos + 1, { "data-n": label }));
        });
        return DecorationSet.create(state.doc, decos);
      },
    },
  });
  const v = new EditorView(holder, {
    state: EditorState.create({ schema: doc.type.schema, doc: ndoc, plugins: [...ctx.editingPlugins(), marks] }),
    attributes: { class: "scribe-text pm-note-text", style: ctx.textStyle(doc.attrs), spellcheck: "true" },
    handleKeyDown(_v, e) {
      if (e.key === "Escape") {
        e.preventDefault();
        closeNote();
        return true;
      }
      return false;
    },
    handleDoubleClick(_v, _pos, e) {
      // On the note's number: back to its reference
      if (e.target.closest?.(".pm-notemark")) {
        const k = editing.kind;
        const i = editing.id;
        closeNote();
        goToRef(k, i);
        return true;
      }
      return false;
    },
    dispatchTransaction(tr) {
      const st = v.state.apply(tr);
      v.updateState(st);
      if (tr.docChanged && editing) {
        clearTimeout(editing.timer);
        editing.timer = setTimeout(commit, 250);
      }
      ctx.notify(st, tr.docChanged);
    },
  });
  editing = { view: v, kind, id: String(id), holder, timer: 0 };
  document.getElementById("scribe-pages")?.classList.add("note-editing");
  ctx.useView(v);
  if (atEnd) v.dispatch(v.state.tr.setSelection(TextSelection.atEnd(v.state.doc)));
  v.focus();
  ctx.notify(v.state, false);
  log.debug(`editing ${kind === "end" ? "endnote" : "footnote"} ${id}`);
}

export function closeNote() {
  if (!editing) return;
  commit();
  const e = editing;
  editing = null;
  e.view.destroy();
  e.holder.remove();
  document.getElementById("scribe-pages")?.classList.remove("note-editing");
  ctx.useView(null);
  // The endnotes are drawn again (the edited one was in their box)
  const main = ctx.main();
  main?.dispatch(main.state.tr.setMeta(key, "redraw").setMeta("addToHistory", false));
  ctx.schedule(true);
  ctx.main()?.focus();
  ctx.notify(ctx.main().state, false);
}

/** The element being edited (layout.js keeps it when it draws the notes again). */
export const editingHolder = (kind, id) => (editing && editing.kind === kind && editing.id === String(id) ? editing.holder : null);

/** Selects a note's reference in the text. */
export function goToRef(kind, id, view = ctx.main()) {
  const r = refsOf(view.state.doc).find((x) => x.kind === kind && x.id === String(id));
  if (!r) return;
  view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, r.pos + 1)).scrollIntoView());
  view.focus();
}

/** Next (dir 1) or previous (-1) reference of a kind from the cursor. */
export function nextRef(kind, dir, view = ctx.main()) {
  if (editing) closeNote();
  const refs = refsOf(view.state.doc).filter((r) => r.kind === kind);
  if (!refs.length) return ctx.notice(t(kind === "end" ? "scribe.note.noEnd" : "scribe.note.noFoot"));
  const from = view.state.selection.from;
  const r = dir > 0 ? refs.find((x) => x.pos >= from) ?? refs[0] : [...refs].reverse().find((x) => x.pos < from - 1) ?? refs[refs.length - 1];
  view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, r.pos + 1)).scrollIntoView());
  view.focus();
}

/** Show Notes: from a reference to its note (and from a note back to the text). */
export function showNotes(view = ctx.main()) {
  if (editing) {
    const { kind, id } = editing;
    closeNote();
    return goToRef(kind, id);
  }
  const st = view.state;
  const before = st.selection.$from.nodeBefore;
  const after = st.selection.$from.nodeAfter;
  const n = before?.type.name === "note_ref" ? before : after?.type.name === "note_ref" ? after : st.selection instanceof NodeSelection && st.selection.node.type.name === "note_ref" ? st.selection.node : null;
  const r = n ? { kind: n.attrs.kind, id: n.attrs.id } : refsOf(st.doc)[0];
  if (r) openNote(r.kind, r.id, true);
  else ctx.notice(t("scribe.note.none"));
}

/** Footnote and Endnote dialog: number format, start, numbering (one kind). */
export function setNoteProps(kind, pr, view = ctx.main()) {
  const notes = notesOf(view.state.doc);
  view.dispatch(view.state.tr.setDocAttribute("notes", { ...notes, pr: { ...(notes.pr ?? {}), [kind]: pr }, prChanged: true, changed: true }));
}

/** Converts all footnotes to endnotes ("foot") or the other way ("end"), or swaps ("swap"). */
export function convertNotes(what, view = ctx.main()) {
  const st = view.state;
  const notes = notesOf(st.doc);
  const tr = st.tr;
  const next = { foot: { ...(notes.foot ?? {}) }, end: { ...(notes.end ?? {}) } };
  let counter = { foot: Number(nextId(notes, "foot")), end: Number(nextId(notes, "end")) };
  const refStyle = { foot: styleIdIn(tr, "footnote reference"), end: styleIdIn(tr, "endnote reference") };
  st.doc.descendants((n, pos) => {
    if (n.type.name !== "note_ref") return true;
    const from = n.attrs.kind === "end" ? "end" : "foot";
    if (!(what === "swap" || what === from)) return false;
    const to = from === "foot" ? "end" : "foot";
    const id = String(counter[to]++);
    const content = JSON.parse(JSON.stringify(notes[from]?.[n.attrs.id]?.content ?? [{ type: "paragraph" }]));
    // The mark inside the note changes kind too
    const fix = (x) => {
      if (x.type === "note_mark") x.attrs = { ...(x.attrs ?? {}), kind: to };
      (x.content ?? []).forEach(fix);
    };
    content.forEach(fix);
    next[to][id] = { content };
    const marks = n.marks.filter((m) => m.type.name !== "cstyle");
    if (refStyle[to]) marks.push(st.schema.marks.cstyle.create({ id: refStyle[to] }));
    tr.setNodeMarkup(pos, null, { ...n.attrs, kind: to, id }, marks);
    return false;
  });
  tr.setDocAttribute("notes", { ...notes, ...next, changed: true });
  view.dispatch(tr);
}

/* ---------- the plugin: numbers, endnotes, copies ---------- */

let endVersion = 0;
function decorations(state) {
  const doc = state.doc;
  const decos = [];
  const refs = refsOf(doc);
  for (const r of refs) decos.push(Decoration.node(r.pos, r.pos + 1, { "data-n": r.label }));
  // Endnotes after the last paragraph
  const ends = [];
  const seen = new Set();
  for (const r of refs) if (r.kind === "end" && !seen.has(r.id)) {
    seen.add(r.id);
    ends.push(r);
  }
  if (ends.length) {
    const sig = editing?.kind === "end" ? `edit-${endVersion}` : `${++endVersion}`;
    decos.push(
      Decoration.widget(
        doc.content.size,
        () => {
          const box = document.createElement("div");
          box.className = "pm-endnotes";
          box.contentEditable = "false";
          box.append(Object.assign(document.createElement("div"), { className: "pm-note-sep" }));
          for (const r of ends) box.append(editingHolder("end", r.id) ?? noteElement(doc, "end", r.id, r.label));
          return box;
        },
        { side: 1, key: `endnotes-${sig}`, ignoreSelection: true, stopEvent: () => true },
      ),
    );
  }
  return DecorationSet.create(doc, decos);
}

/** Copies of a reference (copy and paste) get a note of their own. */
function separateCopies(state) {
  const seen = new Set();
  const notes = notesOf(state.doc);
  let tr = null;
  let next = null;
  state.doc.descendants((n, pos) => {
    if (n.type.name !== "note_ref") return true;
    const kind = n.attrs.kind === "end" ? "end" : "foot";
    const k = `${kind}:${n.attrs.id}`;
    const exists = Boolean(notes[kind]?.[n.attrs.id]);
    if (!seen.has(k) && exists) {
      seen.add(k);
      return false;
    }
    tr ??= state.tr;
    next ??= { ...notes, foot: { ...(notes.foot ?? {}) }, end: { ...(notes.end ?? {}) } };
    const id = nextId(next, kind);
    next[kind][id] = { content: JSON.parse(JSON.stringify(notes[kind]?.[n.attrs.id]?.content ?? [{ type: "paragraph", content: [{ type: "note_mark", attrs: { kind } }, { type: "text", text: " " }] }])) };
    tr.setNodeMarkup(pos, null, { ...n.attrs, id });
    seen.add(`${kind}:${id}`);
    return false;
  });
  if (!tr) return null;
  next.changed = true;
  return tr.setDocAttribute("notes", next);
}

export function notesPlugin() {
  return new Plugin({
    key,
    state: {
      init: (_c, state) => decorations(state),
      apply: (tr, set, _old, state) => (tr.docChanged || tr.getMeta(key) ? decorations(state) : set),
    },
    props: {
      decorations: (state) => key.getState(state),
      handleDoubleClick(view, _pos, e) {
        const ref = e.target.closest?.(".pm-noteref");
        if (ref) {
          openNote(ref.dataset.kind, ref.dataset.id, true);
          return true;
        }
        return false;
      },
      handleDOMEvents: {
        dblclick(_view, e) {
          const note = e.target.closest?.(".pm-endnotes .pm-note:not(.pm-note-edit)");
          if (!note) return false;
          e.preventDefault();
          openNote(note.dataset.kind, note.dataset.id);
          return true;
        },
      },
    },
    appendTransaction: (trs, _old, state) => (trs.some((x) => x.docChanged) ? separateCopies(state) : null),
  });
}
