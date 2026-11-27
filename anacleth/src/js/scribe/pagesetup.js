// Anacleth Scribe: page setup and the commands around pages (stage 7e). Layout tab (margins,
// orientation, size, breaks, Page Setup dialog: PAG-LAY-001/003/005/006/008), Insert tab (page
// break, header, footer, page number: PAG-LAY-002/010/011), View tab (Print Layout, Draft, zoom:
// PAG-UI-003/004/009) and the status bar (page X of Y, zoom slider: PAG-UI-008).
import { closeHistory } from "../../vendor/prosemirror-history/index.js";
import { t } from "../i18n.js";
import { logger } from "../log.js";
import { el, sheetDialog } from "../sheetdlg.js";
import { closePop, popover } from "../ui.js";
import { getView as activeView, insertPageBreak, mainViewOf, onChange } from "./doc.js";

// Page setup always concerns the document (also while a header or footer is being edited)
const getView = () => mainViewOf();
const getState = () => mainViewOf().state;
import { cm, parseLength } from "./dialogs.js";
import { fitZoom, getMode, getZoom, onLayout, pageLabel, pageOfPos, pagesNow, sectionIndexAt, sectionsOf, setMode, setZoom } from "./layout.js";
import { schema } from "./schema.js";

const log = logger("scribe-page");

/* ---------- paper and margins (the product's own presets, PAG-LAY-003/006) ---------- */

/** [code, name, width, height] in twips, portrait. */
export const PAPERS = [
  [9, "A4", 11906, 16838],
  [8, "A3", 16838, 23811],
  [11, "A5", 8391, 11906],
  [13, "B5", 9978, 14173],
  [1, "Letter", 12240, 15840],
  [5, "Legal", 12240, 20160],
];
export const MARGINS = {
  normal: { top: 1417, bottom: 1134, left: 1134, right: 1134 },
  narrow: { top: 720, bottom: 720, left: 720, right: 720 },
  moderate: { top: 1440, bottom: 1440, left: 1080, right: 1080 },
  wide: { top: 1440, bottom: 1440, left: 2880, right: 2880 },
};
const marginKey = (s) => Object.keys(MARGINS).find((k) => ["top", "bottom", "left", "right"].every((m) => Math.abs(MARGINS[k][m] - Math.abs(s[m])) <= 2)) ?? "custom";
const paperOf = (s) => PAPERS.find((p) => (Math.abs(p[2] - Math.min(s.w, s.h)) <= 20 && Math.abs(p[3] - Math.max(s.w, s.h)) <= 20)) ?? null;

/* ---------- sections ---------- */

/** The section the cursor is in: {k, sect, at} (at: position of its break paragraph, null = final). */
export function sectionHere(state = getState()) {
  const i = state.selection.$from.index(0);
  const k = sectionIndexAt(state.doc, i);
  const s = sectionsOf(state.doc)[k];
  return { k, sect: s.sect, at: s.at };
}

/** Writes a section's properties (k-th section) into a transaction. */
function writeSect(tr, k, sect) {
  const secs = sectionsOf(tr.doc);
  const s = secs[k];
  const value = { ...sect, changed: true };
  if (s.at === null || s.final) tr.setDocAttribute("sect", value);
  else tr.setNodeMarkup(s.at, null, { ...tr.doc.nodeAt(s.at).attrs, sect: value });
  return tr;
}

function dispatch(tr, label) {
  const v = getView();
  v.dispatch(closeHistory(tr).scrollIntoView());
  v.focus();
  log.debug(label);
}

/** Page setup for the whole document, this section, or from here on (a new section starts at
 *  the cursor's paragraph). `patch(sect)` returns the changed properties. */
export function applySetup(patch, scope = "all") {
  let state = getState();
  if (scope === "forward") {
    // A next-page section break before the cursor's paragraph, then this new section onward
    const { $from } = state.selection;
    const start = $from.start(1);
    insertSectionBreak("nextPage", start);
    state = getState();
  }
  const tr = state.tr;
  const secs = sectionsOf(state.doc);
  const here = sectionHere(state).k;
  secs.forEach((s, k) => {
    if (scope === "section" && k !== here) return;
    if (scope === "forward" && k < here) return;
    writeSect(tr, k, { ...s.sect, ...patch(s.sect) });
  });
  dispatch(tr, `page setup (${scope})`);
}

/** Inserts a section break at the cursor (or at `at`): the text before it ends the section
 *  that was there, and the new section starts as `type` says (PAG-LAY-001). */
export function insertSectionBreak(type, at = null) {
  const state = getState();
  const tr = state.tr;
  if (at === null && !state.selection.empty) tr.deleteSelection();
  const pos = at ?? tr.selection.from;
  const $pos = tr.doc.resolve(pos);
  if ($pos.depth < 1 || $pos.parent.type !== schema.nodes.paragraph) return false;
  const pPos = $pos.before(1);
  const k = sectionIndexAt(tr.doc, $pos.index(0));
  const old = sectionsOf(tr.doc)[k];
  const cur = old.sect;
  const final = old.at === null || old.final;
  const wasBreak = !final && old.at === pPos;
  tr.split(pos);
  // The text before the break ends a section with the same properties and references
  const p1 = tr.doc.nodeAt(pPos);
  tr.setNodeMarkup(pPos, null, { ...p1.attrs, sect: { ...cur, changed: true } });
  // The rest of the old section starts as asked, linked to the previous headers, numbering on
  const rest = { ...cur, type, pgStart: null, hdr: {}, ftr: {}, titlePg: false, changed: true };
  if (final) tr.setDocAttribute("sect", rest);
  else {
    const at2 = wasBreak ? pPos + p1.nodeSize : tr.mapping.map(old.at);
    tr.setNodeMarkup(at2, null, { ...tr.doc.nodeAt(at2).attrs, sect: rest });
  }
  dispatch(tr, `section break ${type}`);
  return true;
}

/** Different odd and even pages: a setting of the whole document (PAG-LAY-010). */
export function setEvenOdd(on) {
  dispatch(getState().tr.setDocAttribute("evenOdd", on), `odd and even pages ${on ? "on" : "off"}`);
}

/* ---------- page numbers (PAG-LAY-011) ---------- */

/** Puts a page number field in the header or footer of the cursor's section (replacing its
 *  content) or at the cursor. `design`: "plain" or "xofy". */
export function insertPageNumber(where, align = "center", design = "plain") {
  if (where === "here") {
    const v = activeView();
    v.dispatch(closeHistory(v.state.tr.replaceSelectionWith(schema.nodes.field.create({ instr: "PAGE", result: "1" }), true)).scrollIntoView());
    v.focus();
    log.debug("page number at the cursor");
    return;
  }
  const content =
    design === "xofy"
      ? [
          { type: "text", text: `${t("scribe.pn.page")} ` },
          { type: "field", attrs: { instr: "PAGE", result: "1" } },
          { type: "text", text: ` ${t("scribe.pn.of")} ` },
          { type: "field", attrs: { instr: "NUMPAGES", result: "1" } },
        ]
      : [{ type: "field", attrs: { instr: "PAGE", result: "1" } }];
  setHeaderFooter(where === "top" ? "hdr" : "ftr", "default", [{ type: "paragraph", attrs: { align: align === "left" ? null : align }, content }]);
}

/** Replaces (or creates) the header or footer of the cursor's section. */
export function setHeaderFooter(which, kind, content) {
  const state = getState();
  const { k, sect } = sectionHere(state);
  const tr = state.tr;
  const hf = { ...(state.doc.attrs.hf ?? {}) };
  let id = sect[which][kind] ?? effectiveRef(state.doc, k, which, kind);
  if (!id || !hf[id]) {
    id = newHfId(hf, which);
    writeSect(tr, k, { ...sect, [which]: { ...sect[which], [kind]: id } });
  }
  hf[id] = { ...(hf[id] ?? {}), kind: which === "hdr" ? "header" : "footer", content, changed: true };
  tr.setDocAttribute("hf", hf);
  dispatch(tr, `${which === "hdr" ? "header" : "footer"} set`);
}

/** The header or footer reference in force for a section (its own or a previous one's). */
export function effectiveRef(doc, k, which, kind) {
  const secs = sectionsOf(doc);
  for (let i = k; i >= 0; i--) {
    const id = secs[i].sect[which][kind];
    if (id) return id;
  }
  return null;
}

export function newHfId(hf, which) {
  let n = 1;
  while (hf[`rIdScribe${which === "hdr" ? "H" : "F"}${n}`]) n++;
  return `rIdScribe${which === "hdr" ? "H" : "F"}${n}`;
}

/** Removes the page number fields from every header and footer. */
export function removePageNumbers() {
  const state = getState();
  const hf = { ...(state.doc.attrs.hf ?? {}) };
  let n = 0;
  const strip = (nodes) =>
    nodes
      .filter((x) => {
        const drop = x.type === "field" && /^\s*PAGE\b/i.test(x.attrs?.instr ?? "");
        if (drop) n++;
        return !drop;
      })
      .map((x) => (x.content ? { ...x, content: strip(x.content) } : x));
  for (const [id, e] of Object.entries(hf)) {
    const before = n;
    const content = strip(e.content ?? []);
    if (n > before) hf[id] = { ...e, content, changed: true };
  }
  if (!n) return;
  dispatch(state.tr.setDocAttribute("hf", hf), `${n} page number(s) removed`);
}

const PN_FORMATS = ["decimal", "numberInDash", "lowerLetter", "upperLetter", "lowerRoman", "upperRoman"];

/** Format Page Numbers: number format and where numbering starts, for the cursor's section. */
export async function openPageNumberFormat() {
  const { sect } = sectionHere();
  const fmt = el("select");
  for (const f of PN_FORMATS) fmt.add(new Option([1, 2, 3].map((n) => pageLabel(n, f)).join(", ") + (f === "numberInDash" ? "" : ", …"), f));
  fmt.value = sect.pgFmt || "decimal";
  const cont = el("input", { type: "radio", name: "pn-start", checked: sect.pgStart === null || sect.pgStart === undefined });
  const from = el("input", { type: "radio", name: "pn-start", checked: !(sect.pgStart === null || sect.pgStart === undefined) });
  const at = el("input", { type: "text", value: String(sect.pgStart ?? 1), className: "pn-at" });
  at.addEventListener("focus", () => (from.checked = true));
  const body = el(
    "div",
    { className: "pg-dialog" },
    el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.pn.format") }), fmt),
    el("p", { className: "pg-sub", textContent: t("scribe.pn.numbering") }),
    el("label", { className: "check" }, cont, el("span", { textContent: t("scribe.pn.continue") })),
    el("label", { className: "check" }, from, el("span", { textContent: t("scribe.pn.startat") }), at),
  );
  const r = await sheetDialog({ title: t("scribe.pn.title"), body, cls: "pg-small", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  if (r !== "ok") return getView().focus();
  const n = parseInt(at.value, 10);
  applySetup(() => ({ pgFmt: fmt.value === "decimal" ? null : fmt.value, pgStart: from.checked && Number.isFinite(n) && n >= 0 ? n : null }), "section");
}

/* ---------- Page Setup dialog (PAG-LAY-008) ---------- */

const ORIENT = ["portrait", "landscape"];
const SECT_TYPES = ["nextPage", "continuous", "evenPage", "oddPage"];

export async function openPageSetup(tab = "margins") {
  const state = getState();
  const { sect } = sectionHere(state);
  const many = sectionsOf(state.doc).length > 1;
  const len = (tw) => el("input", { type: "text", value: cm(Math.abs(tw)) });
  const f = {
    top: len(sect.top), bottom: len(sect.bottom), left: len(sect.left), right: len(sect.right), gutter: len(sect.gutter || 0),
    header: len(sect.header), footer: len(sect.footer),
    w: len(sect.w), h: len(sect.h),
  };
  const orient = ORIENT.map((o) => el("input", { type: "radio", name: "pg-orient", value: o, checked: (sect.orient === "landscape" ? "landscape" : "portrait") === o }));
  const swap = () => {
    const w = parseLength(f.w.value);
    const h = parseLength(f.h.value);
    const land = orient[1].checked;
    if (w && h && (land ? w < h : w > h)) [f.w.value, f.h.value] = [f.h.value, f.w.value];
    preview();
  };
  orient.forEach((o) => o.addEventListener("change", swap));
  const paper = el("select");
  for (const p of PAPERS) paper.add(new Option(`${p[1]} (${cm(p[2]).replace(" cm", "")} × ${cm(p[3])})`, String(p[0])));
  paper.add(new Option(t("scribe.pg.customsize"), "custom"));
  paper.value = String(paperOf(sect)?.[0] ?? "custom");
  paper.addEventListener("change", () => {
    const p = PAPERS.find((x) => String(x[0]) === paper.value);
    if (!p) return;
    const land = orient[1].checked;
    f.w.value = cm(land ? p[3] : p[2]);
    f.h.value = cm(land ? p[2] : p[3]);
    preview();
  });
  for (const k of ["w", "h"]) f[k].addEventListener("input", () => (paper.value = "custom"));
  const type = el("select");
  for (const ty of SECT_TYPES) type.add(new Option(t(`scribe.break.sect.${ty}`), ty));
  type.value = SECT_TYPES.includes(sect.type) ? sect.type : "nextPage";
  const evenOdd = el("input", { type: "checkbox", checked: Boolean(state.doc.attrs.evenOdd) });
  const titlePg = el("input", { type: "checkbox", checked: Boolean(sect.titlePg) });
  const valign = el("select");
  for (const v of ["top", "center", "both", "bottom"]) valign.add(new Option(t(`scribe.pg.valign.${v}`), v));
  valign.value = sect.vAlign || "top";
  const scope = el("select");
  scope.add(new Option(t("scribe.pg.scope.all"), "all"));
  if (many) scope.add(new Option(t("scribe.pg.scope.section"), "section"));
  scope.add(new Option(t("scribe.pg.scope.forward"), "forward"));
  scope.value = many ? "section" : "all";
  // A small picture of the page
  const pic = el("div", { className: "pg-pic" }, el("div", { className: "pg-pic-text" }));
  const preview = () => {
    const w = parseLength(f.w.value) || sect.w;
    const h = parseLength(f.h.value) || sect.h;
    const k = 90 / Math.max(w, h);
    Object.assign(pic.style, { width: `${w * k}px`, height: `${h * k}px` });
    const m = (x) => `${(parseLength(f[x].value) || 0) * k}px`;
    Object.assign(pic.firstChild.style, { top: m("top"), bottom: m("bottom"), left: m("left"), right: m("right") });
  };
  for (const x of Object.values(f)) x.addEventListener("input", preview);
  const field = (label, x) => el("label", { className: "fc-field" }, el("span", { textContent: label }), x);
  const radio = (o) => el("label", { className: "check" }, o, el("span", { textContent: t(`page.${o.value}`) }));
  const panes = {
    margins: el(
      "div",
      { className: "pg-pane" },
      el("p", { className: "pg-sub", textContent: t("page.margins") }),
      el("div", { className: "pg-grid" }, field(t("scribe.pg.top"), f.top), field(t("scribe.pg.bottom"), f.bottom), field(t("scribe.pg.left"), f.left), field(t("scribe.pg.right"), f.right), field(t("scribe.pg.gutter"), f.gutter)),
      el("p", { className: "pg-sub", textContent: t("page.orientation") }),
      el("div", { className: "pg-row" }, ...orient.map(radio)),
    ),
    paper: el(
      "div",
      { className: "pg-pane" },
      field(t("scribe.pg.size"), paper),
      el("div", { className: "pg-grid" }, field(t("page.width"), f.w), field(t("page.height"), f.h)),
    ),
    layout: el(
      "div",
      { className: "pg-pane" },
      field(t("scribe.pg.sectstart"), type),
      el("p", { className: "pg-sub", textContent: t("scribe.pg.hf") }),
      el("label", { className: "check" }, evenOdd, el("span", { textContent: t("scribe.hf.evenodd") })),
      el("label", { className: "check" }, titlePg, el("span", { textContent: t("scribe.hf.first") })),
      el("div", { className: "pg-grid" }, field(t("scribe.pg.fromedge.h"), f.header), field(t("scribe.pg.fromedge.f"), f.footer)),
      field(t("scribe.pg.valign"), valign),
    ),
  };
  const bar = el("div", { className: "fc-tabs", role: "tablist" });
  const host = el("div", { className: "fc-body pg-body" });
  const show = (name) => {
    host.replaceChildren(panes[name]);
    bar.querySelectorAll(".fc-tab").forEach((b) => b.setAttribute("aria-selected", String(b.dataset.tab === name)));
  };
  for (const name of Object.keys(panes)) {
    const b = el("button", { type: "button", className: "fc-tab", textContent: t(`scribe.pg.tab.${name}`) });
    b.dataset.tab = name;
    b.addEventListener("click", () => show(name));
    bar.append(b);
  }
  show(tab);
  const body = el("div", { className: "pg-dialog" }, bar, el("div", { className: "pg-main" }, host, el("div", { className: "pg-side" }, el("p", { className: "pg-sub", textContent: t("scribe.pg.preview") }), pic, field(t("scribe.pg.scope"), scope))));
  preview();
  const r = await sheetDialog({ title: t("scribe.pg.title"), body, cls: "pg-setup", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  if (r !== "ok") return getView().focus();
  const read = (x, keep) => {
    const v = parseLength(f[x].value);
    return v === null || v < 0 ? keep : v;
  };
  const w = read("w", sect.w);
  const h = read("h", sect.h);
  if (w < 1440 || h < 1440 || w > 31680 || h > 31680) {
    log.warn("page setup: paper size out of range");
    return getView().focus();
  }
  const land = orient[1].checked;
  const p = PAPERS.find((x) => String(x[0]) === paper.value);
  const patch = (s) => {
    const out = {
      top: Math.sign(s.top || 1) * read("top", Math.abs(s.top)),
      bottom: Math.sign(s.bottom || 1) * read("bottom", Math.abs(s.bottom)),
      left: read("left", s.left),
      right: read("right", s.right),
      gutter: read("gutter", s.gutter || 0),
      header: read("header", s.header),
      footer: read("footer", s.footer),
      w: land ? Math.max(w, h) : Math.min(w, h),
      h: land ? Math.min(w, h) : Math.max(w, h),
      orient: land ? "landscape" : "portrait",
      code: p ? p[0] : null,
      titlePg: titlePg.checked,
      vAlign: valign.value === "top" ? null : valign.value,
    };
    if (scope.value !== "all" || s === sect) out.type = type.value;
    return out;
  };
  if (evenOdd.checked !== Boolean(getState().doc.attrs.evenOdd)) setEvenOdd(evenOdd.checked);
  applySetup(patch, scope.value);
}

/* ---------- the ribbon ---------- */

const ICONS = {
  margins: '<rect x="5" y="3" width="14" height="18" rx="1"/><path d="M8 3v18M16 3v18M5 7h14M5 17h14" stroke-dasharray="1.5 1.5"/>',
  orientation: '<rect x="4" y="7" width="16" height="11" rx="1"/><path d="M8 3h8v4" />',
  size: '<rect x="6" y="3" width="12" height="18" rx="1"/><path d="M9 7h6M9 11h6"/>',
  breaks: '<path d="M6 3v6h12V3M6 21v-6h12v6"/><path d="M3 12h3M9 12h2M13 12h2M18 12h3"/>',
  setup: '<rect x="5" y="3" width="14" height="18" rx="1"/><circle cx="12" cy="12" r="3"/><path d="M12 7v2M12 15v2M7 12h2M15 12h2"/>',
  pagebreak: '<path d="M6 3v7h12V3M6 21v-7h12v7"/><path d="M3 12h18" stroke-dasharray="2 2"/>',
  header: '<rect x="5" y="3" width="14" height="18" rx="1"/><path d="M5 8h14" /><path d="M8 5.5h8" stroke-width="2"/>',
  footer: '<rect x="5" y="3" width="14" height="18" rx="1"/><path d="M5 16h14" /><path d="M8 18.5h8" stroke-width="2"/>',
  pagenum: '<rect x="5" y="3" width="14" height="18" rx="1"/><path d="M11 15.5h2.5M12.2 15.5V11l-1.2.8"/>',
  print: '<rect x="5" y="3" width="14" height="18" rx="1"/><path d="M8 7h8M8 10h8M8 13h8M8 16h5"/>',
  draft: '<path d="M5 5h14M5 9h14M5 13h14M5 17h9"/>',
  zoom: '<circle cx="10.5" cy="10.5" r="6"/><path d="m15 15 5 5M8 10.5h5M10.5 8v5"/>',
  hundred: '<rect x="4" y="4" width="16" height="16" rx="2"/><path d="M8 15V9l2 2 2-2v6M15 9v6"/>',
  onepage: '<rect x="7" y="3" width="10" height="18" rx="1"/><path d="M4 12h2M18 12h2"/>',
  pagewidth: '<rect x="4" y="5" width="16" height="16" rx="1"/><path d="M2 3h20M5 3l-2 0M19 3h2"/>',
};

function cmd(icon, label, fn, small = false, tip = label) {
  const b = el("button", { className: small ? "cmd small" : "cmd" });
  b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${ICONS[icon]}</svg><span></span>`;
  b.querySelector("span").textContent = label;
  b.title = tip;
  b.addEventListener("mousedown", (e) => e.preventDefault());
  b.addEventListener("click", (e) => fn(e.currentTarget));
  return b;
}

function group(label, ...kids) {
  const g = el("div", { className: "group" });
  g.append(el("div", { className: "cmds" }, ...kids), el("span", { className: "label", textContent: label }));
  return g;
}

function launcher(tip, run) {
  const b = el("button", { className: "launch", title: tip });
  b.innerHTML = '<svg viewBox="0 0 14 14" aria-hidden="true"><path d="M3 3h6M3 3v6M3 3l7 7M13 13H8M13 13V8"/></svg>';
  b.addEventListener("mousedown", (e) => e.preventDefault());
  b.addEventListener("click", run);
  return b;
}

/** A menu of [label, run, checked] items; null makes a separator, a string a heading. */
function choiceMenu(anchor, items) {
  popover(anchor, (pop) => {
    pop.classList.add("border-pop");
    for (const it of items) {
      if (it === null) {
        pop.append(el("div", { className: "menu-sep" }));
        continue;
      }
      if (typeof it === "string") {
        pop.append(el("div", { className: "menu-head", textContent: it }));
        continue;
      }
      const [label, fn, on, hint] = it;
      const x = el("button", { className: "menu-item" });
      x.innerHTML = "<span></span><kbd></kbd>";
      x.firstChild.textContent = label;
      x.lastChild.textContent = on ? "✓" : (hint ?? "");
      x.addEventListener("mousedown", (e) => e.preventDefault());
      x.addEventListener("click", () => {
        closePop();
        fn();
      });
      pop.append(x);
    }
  });
}

/** Layout › Page Setup. */
export function layoutGroups() {
  const margins = cmd("margins", t("page.margins"), (b) => {
    const s = sectionHere().sect;
    const k = marginKey(s);
    choiceMenu(b, [
      ...Object.keys(MARGINS).map((name) => {
        const m = MARGINS[name];
        return [`${t(`scribe.pg.m.${name}`)}  —  ${t("scribe.pg.m.desc", { top: cm(m.top), bottom: cm(m.bottom), left: cm(m.left), right: cm(m.right) })}`, () => applySetup(() => ({ ...m })), k === name];
      }),
      null,
      [t("page.margins.customdlg"), () => openPageSetup("margins"), k === "custom"],
    ]);
  });
  const orientation = cmd("orientation", t("page.orientation"), (b) => {
    const s = sectionHere().sect;
    const set = (land) => applySetup((x) => ({ orient: land ? "landscape" : "portrait", w: land ? Math.max(x.w, x.h) : Math.min(x.w, x.h), h: land ? Math.min(x.w, x.h) : Math.max(x.w, x.h) }));
    choiceMenu(b, [
      [t("page.portrait"), () => set(false), s.orient !== "landscape"],
      [t("page.landscape"), () => set(true), s.orient === "landscape"],
    ]);
  });
  const size = cmd("size", t("scribe.pg.size"), (b) => {
    const s = sectionHere().sect;
    const cur = paperOf(s);
    choiceMenu(b, [
      ...PAPERS.map((p) => [`${p[1]}  ${cm(p[2]).replace(" cm", "")} × ${cm(p[3])}`, () => applySetup((x) => (x.orient === "landscape" ? { w: p[3], h: p[2], code: p[0] } : { w: p[2], h: p[3], code: p[0] })), cur?.[0] === p[0]]),
      null,
      [t("scribe.pg.moresizes"), () => openPageSetup("paper")],
    ]);
  });
  const breaks = cmd("breaks", t("scribe.break.menu"), (b) =>
    choiceMenu(b, [
      t("scribe.break.pages"),
      [t("scribe.break.page"), () => insertPageBreak("page")(), false, "Ctrl+Invio"],
      [t("scribe.break.column"), () => insertPageBreak("column")(), false, "Ctrl+Maiusc+Invio"],
      t("scribe.break.sections"),
      ...SECT_TYPES.map((ty) => [t(`scribe.break.sect.${ty}`), () => insertSectionBreak(ty)]),
    ]),
  );
  const g = group(t("group.pagesetup"), margins, orientation, size, breaks);
  g.append(launcher(t("scribe.pg.title"), () => openPageSetup()));
  return [g];
}

/** Insert › Pages and Header & Footer. */
export function insertGroups() {
  const hfMenu = (which) => (b) => {
    const label = which === "hdr" ? t("scribe.hf.header") : t("scribe.hf.footer");
    choiceMenu(b, [
      [t("scribe.hf.blank"), () => setHeaderFooter(which, "default", [{ type: "paragraph" }]) || editHere(which)],
      [t("scribe.hf.threecols"), () => setHeaderFooter(which, "default", [{ type: "paragraph", attrs: { tabs: [{ pos: 4513, val: "center", leader: "none" }, { pos: 9026, val: "right", leader: "none" }] }, content: [{ type: "text", text: `[${t("scribe.hf.type")}]\t[${t("scribe.hf.type")}]\t[${t("scribe.hf.type")}]` }] }]) || editHere(which)],
      null,
      [t("scribe.hf.edit", { what: label.toLowerCase() }), () => editHere(which)],
      [t("scribe.hf.remove", { what: label.toLowerCase() }), () => removeHeaderFooter(which)],
    ]);
  };
  const pagenum = cmd("pagenum", t("scribe.pn.menu"), (b) =>
    choiceMenu(b, [
      t("scribe.pn.top"),
      ...["left", "center", "right"].map((a) => [t(`scribe.pn.${a}`), () => insertPageNumber("top", a)]),
      t("scribe.pn.bottom"),
      ...["left", "center", "right"].map((a) => [t(`scribe.pn.${a}`), () => insertPageNumber("bottom", a)]),
      [t("scribe.pn.xofy"), () => insertPageNumber("bottom", "center", "xofy")],
      null,
      [t("scribe.pn.here"), () => insertPageNumber("here")],
      [t("scribe.pn.title") + "…", () => openPageNumberFormat()],
      [t("scribe.pn.remove"), () => removePageNumbers()],
    ]),
  );
  return [
    group(t("group.pages"), cmd("pagebreak", t("scribe.break.page"), () => insertPageBreak("page")(), false, `${t("scribe.break.page")} (Ctrl+Invio)`)),
    group(t("group.hf"), cmd("header", t("scribe.hf.header"), hfMenu("hdr")), cmd("footer", t("scribe.hf.footer"), hfMenu("ftr")), pagenum),
  ];
}

let hfEditor = null;
/** hf.js registers how to edit a header or footer. */
export const setHfEditor = (fn) => (hfEditor = fn);
function editHere(which) {
  const k = pageOfPos(getState().selection.head);
  hfEditor?.(k, which === "hdr" ? "header" : "footer");
}

function removeHeaderFooter(which) {
  const state = getState();
  const tr = state.tr;
  sectionsOf(state.doc).forEach((s, k) => {
    if (Object.keys(s.sect[which]).length) writeSect(tr, k, { ...s.sect, [which]: {} });
  });
  dispatch(tr, `${which === "hdr" ? "headers" : "footers"} removed`);
}

/** View › Views and Zoom. */
export function viewGroups() {
  const views = group(
    t("group.views"),
    cmd("print", t("scribe.view.print"), () => setMode("print"), false, `${t("scribe.view.print")} (Ctrl+Alt+P)`),
    cmd("draft", t("scribe.view.draft"), () => setMode("draft"), false, `${t("scribe.view.draft")} (Ctrl+Alt+N)`),
  );
  views.querySelectorAll(".cmd").forEach((b, i) => b.setAttribute("aria-pressed", String((i === 0) === (getMode() === "print"))));
  const zoom = group(
    t("group.zoom"),
    cmd("zoom", t("zoom.cmd"), () => zoomDialog()),
    cmd("hundred", "100%", () => setZoom(100)),
    cmd("onepage", t("scribe.zoom.page"), () => fitZoom("page")),
    cmd("pagewidth", t("scribe.zoom.width"), () => fitZoom("width")),
  );
  return [views, zoom];
}

async function zoomDialog() {
  const choices = ["200", "100", "75", "width", "page"];
  const radios = choices.map((v) => el("input", { type: "radio", name: "zoom-c", value: v, checked: v === String(Math.round(getZoom() * 100)) }));
  const pct = el("input", { type: "number", min: "10", max: "500", value: String(Math.round(getZoom() * 100)) });
  const label = (v) => (v === "width" ? t("scribe.zoom.width") : v === "page" ? t("scribe.zoom.page") : `${v}%`);
  radios.forEach((r) => r.addEventListener("change", () => /^\d+$/.test(r.value) && (pct.value = r.value)));
  const body = el("div", { className: "pg-dialog zoom-dialog" }, ...radios.map((r) => el("label", { className: "check" }, r, el("span", { textContent: label(r.value) }))), el("label", { className: "fc-field" }, el("span", { textContent: t("zoom.custom.label") }), pct));
  const r = await sheetDialog({ title: t("zoom.title"), body, cls: "pg-small", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  if (r === "ok") {
    const c = radios.find((x) => x.checked)?.value;
    if (c === "width" || c === "page") fitZoom(c);
    else setZoom(Number(pct.value) || 100);
  }
  getView().focus();
}

/* ---------- status bar ---------- */

function statusZoom() {
  const box = el("span", { className: "zoom-ctl" });
  const b = (text, title, fn) => {
    const x = el("button", { type: "button", textContent: text, title });
    x.addEventListener("click", fn);
    return x;
  };
  const slider = el("input", { type: "range", min: "10", max: "500", step: "5", value: "100", title: t("zoom.slider") });
  slider.addEventListener("input", () => setZoom(Number(slider.value)));
  const pct = b("100%", t("zoom.title"), () => zoomDialog());
  pct.className = "zoom-pct";
  const step = (d) => () => setZoom(Math.round((getZoom() * 100 + d) / 10) * 10);
  box.append(b("−", t("zoom.out"), step(-10)), slider, b("+", t("zoom.in"), step(10)), pct);
  onLayout(() => {
    const p = Math.round(getZoom() * 100);
    slider.value = String(p);
    pct.textContent = `${p}%`;
  });
  return box;
}

function showPageStatus() {
  const box = document.getElementById("status-page");
  if (!box) return;
  const pages = pagesNow();
  if (getMode() !== "print" || !pages.length) {
    box.textContent = "";
    return;
  }
  const k = pageOfPos(getState().selection.head);
  box.textContent = t("scribe.status.page", { n: k + 1, m: pages.length });
}

export function initPageSetup() {
  const right = document.getElementById("status-right");
  right?.before(statusZoom());
  let timer = 0;
  const later = () => {
    clearTimeout(timer);
    timer = setTimeout(showPageStatus, 120);
  };
  onChange(later);
  onLayout(later);
  // Ctrl + / Ctrl - / Ctrl 0: zoom (PAG-UI-009)
  document.addEventListener(
    "keydown",
    (e) => {
      if (!(e.ctrlKey || e.metaKey) || e.altKey || document.querySelector(".overlay")) return;
      if (e.key === "+" || e.key === "=") setZoom(Math.round((getZoom() * 100 + 10) / 10) * 10);
      else if (e.key === "-") setZoom(Math.round((getZoom() * 100 - 10) / 10) * 10);
      else if (e.key === "0" && !e.shiftKey) setZoom(100);
      else return;
      e.preventDefault();
      e.stopPropagation();
    },
    true,
  );
}
