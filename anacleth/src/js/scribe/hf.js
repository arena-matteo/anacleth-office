// Anacleth Scribe: editing headers and footers (PAG-LAY-010/011, stage 7e). Double-click the top
// or bottom margin of a page (or Insert › Header/Footer › Edit): an editor opens on that page's
// header or footer, the body is dimmed and the contextual "Header & Footer" tab appears. The
// ribbon and the keys act on the header while it is open (doc.js useView). Each change is
// copied into the document (doc attribute `hf`), so the other pages follow at once.
import { Node as PMNode } from "../../vendor/prosemirror-model/index.js";
import { EditorState } from "../../vendor/prosemirror-state/index.js";
import { EditorView } from "../../vendor/prosemirror-view/index.js";
import { closeHistory } from "../../vendor/prosemirror-history/index.js";
import { contextTab } from "../context.js";
import { t } from "../i18n.js";
import { logger } from "../log.js";
import { el } from "../sheetdlg.js";
import { placeStaticImages } from "./images.js";
import { editingPlugins, mainViewOf, notifyListeners, onBeforeLoad, useView } from "./doc.js";
import { cm, parseLength } from "./dialogs.js";
import { afterLayout, onHeaderFooter, pagesNow, schedule, sectionsOf, zoneAt } from "./layout.js";
import { effectiveRef, insertPageNumber, newHfId, openPageNumberFormat, setHfEditor } from "./pagesetup.js";
import { docTextStyle, schema } from "./schema.js";

const log = logger("scribe-hf");

let edit = null; // {view, id, which, kind, s, page, box}
let commitTimer = null;

const main = () => mainViewOf();

/** Writes a section's properties (`k`) into a transaction of the main document. */
function writeSect(tr, k, sect) {
  const s = sectionsOf(tr.doc)[k];
  const value = { ...sect, changed: true };
  if (s.at === null || s.final) tr.setDocAttribute("sect", value);
  else tr.setNodeMarkup(s.at, null, { ...tr.doc.nodeAt(s.at).attrs, sect: value });
}

/** Opens the header ("header") or footer ("footer") of page `k` for editing. */
export function openHeaderFooter(k, where) {
  if (edit) close();
  const p = pagesNow()[k];
  if (!p || p.blank) return;
  const which = where === "footer" ? "ftr" : "hdr";
  let id = which === "hdr" ? p.hdr : p.ftr;
  const doc = main().state.doc;
  if (!id || !doc.attrs.hf?.[id]) {
    // No header here yet: an empty one for this section and this kind of page
    const hf = { ...(doc.attrs.hf ?? {}) };
    id = newHfId(hf, which);
    hf[id] = { kind: which === "hdr" ? "header" : "footer", content: [{ type: "paragraph" }], changed: true };
    const tr = main().state.tr.setDocAttribute("hf", hf);
    const sect = sectionsOf(doc)[p.s].sect;
    writeSect(tr, p.s, { ...sect, [which]: { ...sect[which], [p.kind]: id } });
    main().dispatch(closeHistory(tr));
    log.info(`new ${which === "hdr" ? "header" : "footer"} ${id} (${p.kind}, section ${p.s + 1})`);
    afterLayout(() => mount(k, which));
    schedule(true);
    return;
  }
  mount(k, which);
}

function mount(k, which) {
  const p = pagesNow()[k];
  if (!p) return;
  const id = which === "hdr" ? p.hdr : p.ftr;
  const doc = main().state.doc;
  const entry = id ? doc.attrs.hf?.[id] : null;
  const sheet = document.querySelector(`#scribe-sheets .sheet[data-page="${k}"]`);
  const box = sheet?.querySelector(which === "hdr" ? ".hdr" : ".ftr");
  if (!entry || !box) return;
  const attrs = { ...doc.attrs, hf: null, sect: null };
  let hdoc;
  try {
    hdoc = PMNode.fromJSON(schema, { type: "doc", attrs, content: entry.content?.length ? entry.content : [{ type: "paragraph" }] });
  } catch (e) {
    log.error(`header or footer unreadable: ${e}`);
    return;
  }
  box.classList.add("editing");
  box.replaceChildren();
  const holder = el("div", { className: "hf-holder" });
  const tw = p.g.pw - p.g.left - p.g.right;
  holder.style.width = `${tw}px`;
  const kindLabel = t(`scribe.hf.kind.${which}.${p.kind}`);
  const secs = sectionsOf(doc).length;
  const tag = el("span", { className: "hf-tag", textContent: secs > 1 ? `${kindLabel} — ${t("scribe.hf.section", { n: p.s + 1 })}` : kindLabel });
  box.append(holder, tag);
  const v = new EditorView(holder, {
    state: EditorState.create({ schema, doc: hdoc, plugins: editingPlugins() }),
    attributes: { class: "scribe-text hf-text hf-edit", style: docTextStyle(doc.attrs), spellcheck: "true" },
    handleKeyDown(_v, e) {
      if (e.key === "Escape") {
        e.preventDefault();
        close();
        return true;
      }
      return false;
    },
    dispatchTransaction(tr) {
      const st = v.state.apply(tr);
      v.updateState(st);
      if (tr.docChanged) placeImages();
      if (tr.docChanged) {
        clearTimeout(commitTimer);
        commitTimer = setTimeout(commit, 250);
      }
      notifyListeners(st, tr.docChanged);
    },
  });
  // Floating pictures of the header (logos) stay where they are on the page while it is edited
  const placeImages = () => {
    if (!holder.querySelector('.pm-img:not([data-wrap="inline"])')) return;
    const sr = sheet.getBoundingClientRect();
    placeStaticImages(holder, p, sr, sr.width / (sheet.offsetWidth || sr.width));
  };
  placeImages();
  edit = { view: v, id, which, kind: p.kind, s: p.s, page: k, box };
  document.getElementById("scribe-pages")?.classList.add("hf-editing");
  useView(v);
  v.focus();
  setTimeout(() => edit?.view === v && v.focus(), 0); // after the rest of the double click
  showTab();
  notifyListeners(v.state, false);
  log.debug(`editing ${which === "hdr" ? "header" : "footer"} ${id} on page ${k + 1}`);
}

/** Copies the header or footer being edited into the document. */
function commit() {
  clearTimeout(commitTimer);
  if (!edit) return;
  const doc = main().state.doc;
  const entry = doc.attrs.hf?.[edit.id];
  if (!entry) return;
  const content = edit.view.state.doc.toJSON().content;
  if (JSON.stringify(content) === JSON.stringify(entry.content)) return;
  const hf = { ...doc.attrs.hf, [edit.id]: { ...entry, content, changed: true } };
  main().dispatch(main().state.tr.setDocAttribute("hf", hf));
}

/** Leaves the header or footer: back to the text. */
export function close() {
  if (!edit) return;
  commit();
  const { view: v, box } = edit;
  edit = null;
  v.destroy();
  box.classList.remove("editing");
  box.dataset.sig = "";
  document.getElementById("scribe-pages")?.classList.remove("hf-editing");
  useView(null);
  contextTab.hide();
  schedule(true);
  main().focus();
  notifyListeners(main().state, false);
  log.debug("back to the text");
}

export const editingHeaderFooter = () => Boolean(edit);

/** Changes a page setting while editing, then edits the same place again. */
function changeAndReopen(fn) {
  if (!edit) return;
  const { page, which } = edit;
  close();
  const tr = main().state.tr;
  fn(tr);
  main().dispatch(closeHistory(tr));
  afterLayout(() => openHeaderFooter(Math.min(page, pagesNow().length - 1), which === "hdr" ? "header" : "footer"));
  schedule(true);
}

/** Different odd and even pages (a document-wide setting). */
function setEvenOdd(on) {
  changeAndReopen((tr) => tr.setDocAttribute("evenOdd", on));
}

/** Link to Previous: the section uses the previous section's header (own one dropped), or
 *  gets its own copy to change separately. */
function setLinked(on) {
  if (!edit) return;
  const { s, which, kind } = edit;
  if (s === 0) return;
  changeAndReopen((tr) => {
    const secs = sectionsOf(tr.doc);
    const sect = secs[s].sect;
    const refs = { ...sect[which] };
    if (on) delete refs[kind];
    else {
      const hf = { ...(tr.doc.attrs.hf ?? {}) };
      const prev = effectiveRef(tr.doc, s - 1, which, kind) ?? (kind !== "default" ? effectiveRef(tr.doc, s - 1, which, "default") : null);
      const id = newHfId(hf, which);
      hf[id] = { kind: which === "hdr" ? "header" : "footer", content: prev && hf[prev] ? JSON.parse(JSON.stringify(hf[prev].content)) : [{ type: "paragraph" }], changed: true };
      tr.setDocAttribute("hf", hf);
      refs[kind] = id;
    }
    writeSect(tr, s, { ...sect, [which]: refs });
  });
}

/* ---------- the contextual tab ---------- */

function showTab() {
  contextTab.show(t("scribe.hf.tab"), () => {
    if (!edit) return [];
    const doc = main().state.doc;
    const sect = sectionsOf(doc)[edit.s].sect;
    const linked = edit.s > 0 && !sect[edit.which][edit.kind];
    const check = (label, on, fn, disabled = false) => {
      const x = el("input", { type: "checkbox", checked: on, disabled });
      x.addEventListener("change", () => fn(x.checked));
      return el("label", { className: "tbl-check" }, x, el("span", { textContent: label }));
    };
    const button = (label, fn) => {
      const b = el("button", { className: "cmd small", textContent: label });
      b.addEventListener("mousedown", (e) => e.preventDefault());
      b.addEventListener("click", fn);
      return b;
    };
    const group = (label, ...kids) => {
      const g = el("div", { className: "group" });
      g.append(el("div", { className: "cmds" }, ...kids), el("span", { className: "label", textContent: label }));
      return g;
    };
    const dist = (key, label) => {
      const x = el("input", { type: "text", className: "hf-dist", value: cm(sect[key]) });
      x.addEventListener("keydown", (e) => e.stopPropagation());
      x.addEventListener("change", () => {
        const v = parseLength(x.value);
        if (v === null || v < 0 || v > 7200) return;
        changeAndReopen((tr) => writeSect(tr, edit?.s ?? 0, { ...sectionsOf(tr.doc)[edit?.s ?? 0].sect, [key]: v }));
      });
      return el("label", { className: "pg-scale-row" }, el("span", { textContent: label }), x);
    };
    return [
      group(
        t("scribe.hf.pagenum"),
        button(t("scribe.pn.here"), () => insertPageNumber("here")),
        button(t("scribe.pn.title") + "…", () => openPageNumberFormat()),
      ),
      group(
        t("scribe.hf.navigation"),
        button(edit.which === "hdr" ? t("scribe.hf.gofooter") : t("scribe.hf.goheader"), () => {
          const { page, which } = edit;
          close();
          openHeaderFooter(page, which === "hdr" ? "footer" : "header");
        }),
      ),
      group(
        t("scribe.hf.options"),
        el(
          "div",
          { className: "tbl-options" },
          check(t("scribe.hf.first"), Boolean(sect.titlePg), (on) => changeAndReopen((tr) => writeSect(tr, edit?.s ?? 0, { ...sectionsOf(tr.doc)[edit?.s ?? 0].sect, titlePg: on }))),
          check(t("scribe.hf.evenodd"), Boolean(doc.attrs.evenOdd), (on) => setEvenOdd(on)),
          check(t("scribe.hf.linked"), linked, (on) => setLinked(on), edit.s === 0),
        ),
      ),
      group(t("scribe.hf.position"), el("div", { className: "stack" }, dist("header", t("scribe.hf.fromtop")), dist("footer", t("scribe.hf.frombottom")))),
      group(t("scribe.hf.close.group"), button(t("scribe.hf.close"), () => close())),
    ];
  });
}

/* ---------- setup ---------- */

export function initHeaderFooter() {
  onHeaderFooter((k, where) => openHeaderFooter(k, where));
  setHfEditor((k, where) => openHeaderFooter(k, where));
  onBeforeLoad(() => {
    if (!edit) return;
    edit.view.destroy();
    edit.box.classList.remove("editing");
    edit = null;
    document.getElementById("scribe-pages")?.classList.remove("hf-editing");
    contextTab.hide();
  });
  // A click on the body (or a double-click) while a header is edited goes back to the text
  document.querySelector(".view[data-view=scribe] .desk")?.addEventListener("mousedown", (e) => {
    if (!edit || edit.box.contains(e.target)) return;
    const z = zoneAt(e.clientX, e.clientY);
    if (z && z.where !== "body" && z.page === edit.page && (z.where === "header") === (edit.which === "hdr")) {
      // Around the header being edited (the rest of a double click): it keeps the keyboard
      e.preventDefault();
      edit.view.focus();
      return;
    }
    e.preventDefault();
    close();
  });
}
