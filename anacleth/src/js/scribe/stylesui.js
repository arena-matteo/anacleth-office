// Anacleth Scribe: the styles user interface (PAG-STY-004..009) and the list dialogs
// (PAG-LST-003/008). Home › Styles gallery, the Styles pane, the Apply Styles box, the Modify
// Style / New Style dialog, Create a Style; Set Numbering Value, Adjust List Indents and the
// context menu of list items.
import { TextSelection } from "../../vendor/prosemirror-state/index.js";
import { tableMenuItems } from "./tableui.js";
import { imageMenuItems } from "./imageui.js";
import { fieldMenuItems, linkMenuItems } from "./refsui.js";
import { ask } from "../dialog.js";
import { t } from "../i18n.js";
import { logger } from "../log.js";
import { el, sheetDialog } from "../sheetdlg.js";
import { closePop, FONT_NAMES, fontStack, palette, popover } from "../ui.js";
import {
  adjustListLevel, applyStyle, change, clipboard, continueNumbering, focus, formatAt, getState, getView, listAt, listLevelAt, onChange, PARA_FORMAT,
  paragraphsOf, paragraphValues, restartNumbering, runContexts, setOpeners, SIZES,
} from "./doc.js";
import { cm, openFontDialog, openParagraphDialog, openTabsDialog, parseLength } from "./dialogs.js";
import { TOGGLES } from "./schema.js";
import {
  allStyles, defaultId, describe, findStyle, galleryStyles, isBuiltin, marksToProps, nameTaken, newStyleId, resolveParagraph, styleById,
  styleLabel, withStyle,
} from "./styles.js";

const log = logger("scribe-styles");

/* ---------- helpers ---------- */

const doc = () => getState().doc;
/** The style the selection shows: its character style, else its paragraph style. */
function currentIds() {
  const f = formatAt();
  return { para: f.style, char: f.cstyle };
}

/** Direct paragraph formatting of a paragraph (what a style made from it would take). */
function directParagraph(attrs) {
  const p = {};
  for (const k of PARA_FORMAT) if (attrs[k] !== null && attrs[k] !== undefined) p[k] = attrs[k];
  return p;
}
/** Direct run formatting at the start of the selection, as JSON marks. */
function directMarks() {
  const c = runContexts(getState())[0];
  return c.marks.filter((m) => !["link", "rpr", "cstyle"].includes(m.type.name)).map((m) => m.toJSON());
}

/** Merges marks: those of `over` replace marks of the same type in `base`. */
function mergeMarks(base, over) {
  const types = new Set(over.map((m) => m.type));
  return [...(base ?? []).filter((m) => !types.has(m.type)), ...over];
}

/** Sample look of a style (gallery tiles, pane previews). */
function lookOf(st) {
  const d = doc();
  const r = st.type === "character" ? marksToProps(st.r ?? [], {}, d) : resolveParagraph(d, st.latent ? null : st.id).r;
  // Latent built-ins are shown with their own definition
  const rr = st.latent ? { ...resolveParagraph(d, null).r, ...marksToProps(st.r ?? [], {}, d) } : r;
  return {
    fontFamily: fontStack(rr.font ?? d.attrs.font),
    fontSize: `${Math.max(9, Math.min(rr.size ?? d.attrs.size, 15))}pt`,
    fontWeight: rr.bold ? "700" : "400",
    fontStyle: rr.italic ? "italic" : "normal",
    color: rr.color ? `#${rr.color}` : "",
    textDecoration: rr.underline ? "underline" : "",
    textTransform: rr.caps ? "uppercase" : "",
    fontVariant: rr.smallcaps ? "small-caps" : "",
  };
}

/* ---------- context menu of a style (gallery and pane) ---------- */

function styleMenu(anchor, st) {
  const items = [
    { label: t("scribe.sty.update", { name: styleLabel(st) }), run: () => updateToMatch(st) },
    { label: t("scribe.sty.modify"), run: () => openStyleDialog(st) },
    st.primary
      ? { label: t("scribe.sty.ungallery"), run: () => setPrimary(st, false) }
      : { label: t("scribe.sty.togallery"), run: () => setPrimary(st, true) },
  ];
  if (!isBuiltin(st) && st.id !== defaultId(doc()) && !st.latent) items.push({ label: t("scribe.sty.delete", { name: styleLabel(st) }), run: () => deleteStyle(st) });
  popover(anchor, (pop) => {
    pop.classList.add("border-pop");
    for (const it of items) {
      const b = el("button", { className: "menu-item", textContent: it.label });
      b.addEventListener("mousedown", (e) => e.preventDefault());
      b.addEventListener("click", () => {
        closePop();
        it.run();
      });
      pop.append(b);
    }
  });
}

function setPrimary(st, on) {
  change((tr, d) => tr.setDocAttribute("styles", withStyle(d, st.id, { primary: on })), `style ${st.id} ${on ? "added to" : "removed from"} the gallery`);
}

/** Update [Style] to Match Selection (PAG-STY-007). */
function updateToMatch(st) {
  const state = getState();
  const first = paragraphsOf(state).find((p) => p.node.type.name === "paragraph");
  const own = styleById(state.doc, st.id) ?? st;
  const r = mergeMarks(own.r, directMarks());
  const patch = st.type === "character" ? { r } : { r, p: { ...(own.p ?? {}), ...(first ? directParagraph(first.node.attrs) : {}) } };
  const ok = change((tr, d) => {
    tr.setDocAttribute("styles", withStyle(d, st.id, patch));
    // The selection's own formatting is now the style's
    for (const p of paragraphsOf(state)) if (p.node.type.name === "paragraph") tr.setNodeMarkup(p.pos, null, { ...p.node.attrs, ...Object.fromEntries(PARA_FORMAT.map((k) => [k, null])) });
    const { from, to } = state.selection;
    if (from < to) for (const m of directMarks()) tr.removeMark(from, to, getView().state.schema.marks[m.type]);
  }, `style ${st.id} updated to match the selection`);
  if (ok) log.info(`style updated to match the selection: ${st.id}`);
}

async function deleteStyle(st) {
  const { button } = await ask({
    title: t("scribe.sty.delete.title"),
    text: t("scribe.sty.delete.text", { name: styleLabel(st) }),
    buttons: [
      { id: "cancel", label: t("btn.cancel") },
      { id: "ok", label: t("btn.delete"), primary: true },
    ],
  });
  if (button !== "ok") return focus();
  change((tr, d) => {
    const parent = st.basedOn && styleById(d, st.basedOn) ? st.basedOn : null;
    const list = (d.attrs.styles ?? [])
      .filter((s) => !(s.id === st.id && !s.xml))
      .map((s) => {
        if (s.id === st.id) return { ...s, deleted: true };
        if (s.basedOn === st.id || s.next === st.id) return { ...s, basedOn: s.basedOn === st.id ? parent : s.basedOn, next: s.next === st.id ? null : s.next, xml: null };
        return s;
      });
    tr.setDocAttribute("styles", list);
    // Its text goes to the parent style (or the default one, PAG-STY-009)
    const cstyle = getView().state.schema.marks.cstyle;
    d.descendants((node, pos) => {
      if (node.type.name === "paragraph" && node.attrs.style === st.id) tr.setNodeMarkup(pos, null, { ...node.attrs, style: parent === defaultId(d) ? null : parent });
      if (node.isText && node.marks.some((m) => m.type === cstyle && m.attrs.id === st.id)) tr.removeMark(pos, pos + node.nodeSize, cstyle);
      return node.type.name !== "paragraph" || true;
    });
  }, `style ${st.id} deleted`);
}

/* ---------- Home › Styles gallery (PAG-STY-005) ---------- */

const gallery = { box: null, first: 0, sig: "", tiles: [] };
const VISIBLE = 5;

function tile(st) {
  const b = el("button", { className: "sty-tile", title: styleLabel(st) });
  const sample = el("span", { className: "sty-sample", textContent: "AaBbCc" });
  Object.assign(sample.style, lookOf(st));
  b.append(sample, el("span", { className: "sty-name", textContent: styleLabel(st) }));
  b.addEventListener("mousedown", (e) => e.preventDefault());
  b.addEventListener("click", () => applyStyle(st));
  b.addEventListener("contextmenu", (e) => {
    e.preventDefault();
    styleMenu({ x: e.clientX, y: e.clientY }, st);
  });
  b.dataset.id = st.id;
  return b;
}

function renderGallery() {
  if (!gallery.box?.isConnected || !getState()) return;
  const list = galleryStyles(doc());
  const sig = list.map((s) => `${s.id}:${s.latent ? 1 : 0}:${JSON.stringify(s.r)}`).join("|") + doc().attrs.font;
  if (sig !== gallery.sig) {
    gallery.sig = sig;
    gallery.tiles = list.map(tile);
  }
  gallery.first = Math.max(0, Math.min(gallery.first, Math.max(0, gallery.tiles.length - VISIBLE)));
  gallery.box.replaceChildren(...gallery.tiles.slice(gallery.first, gallery.first + VISIBLE));
  markCurrent();
}

function markCurrent() {
  if (!gallery.box?.isConnected) return;
  const { para, char } = currentIds();
  for (const b of gallery.tiles) b.setAttribute("aria-current", String(b.dataset.id === (char ?? para)));
}

function moreMenu(anchor) {
  popover(anchor, (pop) => {
    pop.classList.add("sty-more");
    const grid = el("div", { className: "sty-grid" });
    for (const st of galleryStyles(doc())) {
      const b = tile(st);
      b.addEventListener("click", closePop);
      grid.append(b);
    }
    pop.append(grid);
    for (const [label, run] of [
      [t("scribe.sty.create"), createFromSelection],
      [t("scribe.sty.clear"), () => applyStyle(allStyles(doc()).find((s) => s.id === defaultId(doc())) ?? { id: "Normal", type: "paragraph", latent: true, name: "Normal" })],
      [t("scribe.sty.applybox"), openApplyStyles],
    ]) {
      const b = el("button", { className: "menu-item", textContent: label });
      b.addEventListener("mousedown", (e) => e.preventDefault());
      b.addEventListener("click", () => {
        closePop();
        run();
      });
      pop.append(b);
    }
  });
}

const ARROW = (d) => `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${d}"/></svg>`;
export function stylesGroup() {
  const g = el("div", { className: "group stylegroup" });
  gallery.box = el("div", { className: "sty-gallery" });
  gallery.sig = "";
  const nav = el("div", { className: "sty-nav" });
  const navBtn = (svg, tip, run) => {
    const b = el("button", { className: "fbtn", title: tip, innerHTML: svg });
    b.addEventListener("mousedown", (e) => e.preventDefault());
    b.addEventListener("click", run);
    return b;
  };
  nav.append(
    navBtn(ARROW("m7 14 5-5 5 5"), t("scribe.sty.prev"), () => {
      gallery.first = Math.max(0, gallery.first - VISIBLE);
      renderGallery();
    }),
    navBtn(ARROW("m7 10 5 5 5-5"), t("scribe.sty.next"), () => {
      gallery.first += VISIBLE;
      renderGallery();
    }),
    navBtn(ARROW("M5 6h14M7 12l5 5 5-5"), t("scribe.sty.more"), (e) => moreMenu(e.currentTarget)),
  );
  const row = el("div", { className: "sty-row" }, gallery.box, nav);
  g.append(row);
  g.insertAdjacentHTML("beforeend", `<span class="label">${t("group.styles")}</span>`);
  const launch = el("button", { className: "launch", title: `${t("scribe.sty.pane")} (Ctrl+Alt+Shift+S)`, innerHTML: '<svg viewBox="0 0 14 14" aria-hidden="true"><path d="M3 3h6M3 3v6M3 3l7 7M13 13H8M13 13V8"/></svg>' });
  launch.addEventListener("mousedown", (e) => e.preventDefault());
  launch.addEventListener("click", togglePane);
  g.append(launch);
  renderGallery();
  return g;
}

/* ---------- the Styles pane (PAG-STY-009) ---------- */

const pane = { el: null, list: null, show: "recommended", preview: false };

function paneStyles() {
  const d = doc();
  const all = allStyles(d);
  if (pane.show === "all") return all.sort((a, b) => styleLabel(a).localeCompare(styleLabel(b)));
  const used = new Set([defaultId(d)]);
  d.descendants((node) => {
    if (node.type.name === "paragraph") {
      if (node.attrs.style) used.add(node.attrs.style);
      return true;
    }
    for (const m of node.marks) if (m.type.name === "cstyle") used.add(m.attrs.id);
    return false;
  });
  if (pane.show === "used") return all.filter((s) => used.has(s.id) && !s.latent).sort((a, b) => styleLabel(a).localeCompare(styleLabel(b)));
  const gal = new Set(galleryStyles(d).map((s) => s.id));
  return all.filter((s) => gal.has(s.id) || used.has(s.id)).sort((a, b) => (gal.has(a.id) ? 0 : 1) - (gal.has(b.id) ? 0 : 1) || styleLabel(a).localeCompare(styleLabel(b)));
}

function renderPane() {
  if (!pane.el || pane.el.hidden || !getState()) return;
  const { para, char } = currentIds();
  const rows = paneStyles().map((st) => {
    const row = el("div", { className: "sp-row" });
    const name = el("button", { className: "sp-name", textContent: styleLabel(st), title: describe(doc(), st) });
    if (pane.preview) Object.assign(name.style, lookOf(st));
    name.addEventListener("mousedown", (e) => e.preventDefault());
    name.addEventListener("click", () => applyStyle(st));
    const kind = el("span", { className: "sp-kind", textContent: st.type === "character" ? "a" : st.link ? "¶a" : "¶", title: t(`scribe.sty.type.${st.type}`) });
    const menuBtn = el("button", { className: "sp-menu", title: t("scribe.sty.options"), innerHTML: ARROW("m7 10 5 5 5-5") });
    menuBtn.addEventListener("mousedown", (e) => e.preventDefault());
    menuBtn.addEventListener("click", () => styleMenu(menuBtn, st));
    row.addEventListener("contextmenu", (e) => {
      e.preventDefault();
      styleMenu({ x: e.clientX, y: e.clientY }, st);
    });
    row.append(name, kind, menuBtn);
    row.setAttribute("aria-current", String(st.id === (char ?? para)));
    return row;
  });
  pane.list.replaceChildren(...rows);
}

function buildPane() {
  const view = document.querySelector('.view[data-view="scribe"]');
  const close = el("button", { className: "sp-close", title: t("btn.close"), innerHTML: ARROW("M6 6l12 12M18 6 6 18") });
  close.addEventListener("click", togglePane);
  pane.list = el("div", { className: "sp-list" });
  const preview = el("input", { type: "checkbox", checked: pane.preview });
  preview.addEventListener("change", () => {
    pane.preview = preview.checked;
    renderPane();
  });
  const show = el("select", { className: "sp-show" });
  for (const k of ["recommended", "used", "all"]) show.add(new Option(t(`scribe.sty.show.${k}`), k));
  show.value = pane.show;
  show.addEventListener("change", () => {
    pane.show = show.value;
    renderPane();
  });
  const newBtn = el("button", { className: "sp-new", textContent: t("scribe.sty.new") });
  newBtn.addEventListener("click", () => openStyleDialog(null));
  pane.el = el(
    "aside",
    { className: "styles-pane", hidden: true },
    el("div", { className: "sp-head" }, el("span", { textContent: t("scribe.sty.pane") }), close),
    pane.list,
    el("div", { className: "sp-foot" }, el("label", { className: "check" }, preview, t("scribe.sty.preview")), el("label", { className: "sp-showlbl" }, t("scribe.sty.show"), show), newBtn),
  );
  view.append(pane.el);
}

export function togglePane() {
  if (!pane.el) buildPane();
  pane.el.hidden = !pane.el.hidden;
  log.debug(`styles pane ${pane.el.hidden ? "closed" : "opened"}`);
  renderPane();
  if (pane.el.hidden) focus();
}

/* ---------- Apply Styles box (Ctrl+Shift+S) ---------- */

async function openApplyStyles() {
  if (document.querySelector(".overlay")) return;
  const d = doc();
  const { para, char } = currentIds();
  const cur = styleById(d, char ?? para) ?? styleById(d, defaultId(d));
  const listId = "sty-names";
  const input = el("input", { type: "text", value: styleLabel(cur) });
  input.setAttribute("list", listId);
  const names = el("datalist", { id: listId }, ...allStyles(d).map((s) => el("option", { value: styleLabel(s) })));
  const body = el("div", { className: "sd-apply" }, el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.sty.name") }), input), names);
  const button = await sheetDialog({
    title: t("scribe.sty.applybox"),
    body,
    cls: "fc-dialog sd-dialog sd-small",
    buttons: [
      { id: "modify", label: t("scribe.sty.modify"), left: true },
      { id: "cancel", label: t("btn.cancel") },
      { id: "ok", label: t("scribe.sty.apply"), primary: true, onClick: () => Boolean(input.value.trim()) },
    ],
    onOpen: () => input.select(),
  });
  const typed = input.value.trim();
  const st = typed ? findStyle(doc(), typed) : null;
  if (button === "modify" && st) return openStyleDialog(st);
  if (button !== "ok") return focus();
  if (st) return applyStyle(st);
  // A new name: a new style from the selection, as the reference does
  return createStyle(typed);
}

/* ---------- Create a Style (PAG-STY-008) ---------- */

async function createFromSelection() {
  const input = el("input", { type: "text", value: t("scribe.sty.newname") });
  const body = el("div", { className: "sd-apply" }, el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.sty.name") }), input));
  const valid = () => {
    const n = input.value.trim();
    if (!n || nameTaken(doc(), n)) {
      input.focus();
      input.select();
      return false;
    }
    return true;
  };
  const button = await sheetDialog({
    title: t("scribe.sty.create.title"),
    body,
    cls: "fc-dialog sd-dialog sd-small",
    buttons: [
      { id: "modify", label: t("scribe.sty.modify"), left: true, onClick: valid },
      { id: "cancel", label: t("btn.cancel") },
      { id: "ok", label: t("btn.ok"), primary: true, onClick: valid },
    ],
    onOpen: () => input.select(),
  });
  if (button === "modify") return openStyleDialog(null, input.value.trim());
  if (button !== "ok") return focus();
  return createStyle(input.value.trim());
}

/** A new paragraph style from the selection's formatting, applied to it. */
function createStyle(name, def = null) {
  const state = getState();
  const d = state.doc;
  const first = paragraphsOf(state).find((p) => p.node.type.name === "paragraph");
  const id = newStyleId(d, name);
  const st = def ?? {
    id, type: "paragraph", name, basedOn: first?.node.attrs.style ?? defaultId(d), next: id, custom: true, primary: true,
    p: first ? directParagraph(first.node.attrs) : {}, r: directMarks(),
  };
  st.id = id;
  st.xml = null;
  change((tr, dd) => {
    tr.setDocAttribute("styles", [...(dd.attrs.styles ?? []), st]);
    if (st.type === "character") {
      const { from, to } = state.selection;
      if (from < to) tr.addMark(from, to, getView().state.schema.marks.cstyle.create({ id }));
      return;
    }
    for (const p of paragraphsOf(state)) if (p.node.type.name === "paragraph") tr.setNodeMarkup(p.pos, null, { ...p.node.attrs, ...Object.fromEntries(PARA_FORMAT.map((k) => [k, null])), style: id });
  }, `style ${id} created`);
  log.info(`new style ${id}`);
}

/* ---------- Modify Style / New Style dialog (PAG-STY-006) ---------- */

const ALIGNS = ["left", "center", "right", "justify"];
const ICON = {
  left: "M4 6h16M4 10h10M4 14h16M4 18h10",
  center: "M4 6h16M7 10h10M4 14h16M7 18h10",
  right: "M4 6h16M10 10h10M4 14h16M10 18h10",
  justify: "M4 6h16M4 10h16M4 14h16M4 18h16",
};

/**
 * Opens the dialog for style `st` (null: a new style, named `name`). Everything is changed on
 * a draft; OK replaces the definition in one undo step and the text using it follows.
 */
export async function openStyleDialog(st, name = null) {
  if (document.querySelector(".overlay")) return;
  const d = doc();
  const creating = !st;
  const firstPara = paragraphsOf(getState()).find((p) => p.node.type.name === "paragraph");
  const own = st ? (styleById(d, st.id) ?? st) : null;
  const draft = own
    ? { ...own, p: { ...(own.p ?? {}) }, r: [...(own.r ?? [])] }
    : {
        id: "__new__", type: "paragraph", name: name ?? t("scribe.sty.newname"), basedOn: firstPara?.node.attrs.style ?? defaultId(d), next: null, custom: true, primary: true,
        p: firstPara ? directParagraph(firstPara.node.attrs) : {}, r: directMarks(),
      };
  // The document as it would be with the draft: what the draft inherits and shows
  const fake = () => {
    const list = (d.attrs.styles ?? []).filter((s) => s.id !== draft.id);
    const fixed = draft.r.map((m) => (m.type === "font" && m.attrs?.family === "@major" ? { type: "font", attrs: { family: d.attrs.major ?? "Calibri Light" } } : m));
    return { attrs: { ...d.attrs, styles: [...list, { ...draft, r: fixed, latent: false }] } };
  };
  const resolved = () => {
    const f = fake();
    return draft.type === "character" ? { p: {}, r: { ...resolveParagraph(f, null).r, ...marksToProps(fixedR(), {}, f) } } : resolveParagraph(f, draft.id);
  };
  const fixedR = () => draft.r.map((m) => (m.type === "font" && m.attrs?.family === "@major" ? { type: "font", attrs: { family: d.attrs.major ?? "Calibri Light" } } : m));
  const inherited = () => {
    const f = fake();
    const base = draft.basedOn ? (draft.type === "character" ? marksToProps([], {}) : resolveParagraph(f, draft.basedOn).r) : {};
    return { font: d.attrs.font, size: d.attrs.size, ...base };
  };
  const inheritedP = () => (draft.basedOn && draft.type === "paragraph" ? resolveParagraph(fake(), draft.basedOn).p : {});

  // Targets for the Font, Paragraph and Tabs dialogs (they edit the draft)
  const runValues = () => {
    const r = { font: d.attrs.font, size: d.attrs.size, ...resolved().r };
    return {
      font: r.font, size: r.size, bold: Boolean(r.bold), italic: Boolean(r.italic), underline: r.underline?.style ?? null, underlineColor: r.underline?.color ?? null,
      strike: Boolean(r.strike), dstrike: Boolean(r.dstrike), script: r.script ?? null, color: r.color ?? null, caps: Boolean(r.caps), smallcaps: Boolean(r.smallcaps),
      hidden: Boolean(r.hidden), shading: r.shading ?? null, highlight: r.highlight ?? null,
    };
  };
  const setRun = (pairs) => {
    const base = inherited();
    for (const [n, attrs] of pairs) {
      draft.r = draft.r.filter((m) => m.type !== n);
      if (TOGGLES.includes(n)) {
        const want = Boolean(attrs) && !attrs.off;
        if (want !== Boolean(base[n])) draft.r.push(want ? { type: n } : { type: n, attrs: { off: true } });
      } else if (attrs) draft.r.push({ type: n, attrs });
    }
    refresh();
  };
  const setPara = (patch) => {
    for (const [k, v] of Object.entries(patch)) {
      if (v === null || v === undefined) delete draft.p[k];
      else draft.p[k] = v;
    }
    refresh();
  };
  const fontTarget = { label: draft.name, format: runValues, base: inherited, apply: setRun };
  const paraTarget = { label: draft.name, format: () => paragraphValuesOf(resolved().p), apply: setPara };
  const paragraphValuesOf = (p) => {
    const v = paragraphValues(p, d.attrs);
    return { ...v, tabs: JSON.parse(v.tabs) };
  };

  // Properties
  const nameBox = el("input", { type: "text", value: creating ? draft.name : styleLabel(draft) });
  nameBox.disabled = Boolean(own && isBuiltin(own));
  const typeSel = el("select");
  for (const k of ["paragraph", "character"]) typeSel.add(new Option(t(`scribe.sty.type.${k}`), k));
  typeSel.value = draft.type;
  typeSel.disabled = !creating;
  const basedSel = el("select");
  const nextSel = el("select");
  const descendants = (id) => {
    // Styles based (directly or not) on this one cannot be its parent
    const out = new Set([id]);
    for (let grew = true; grew; ) {
      grew = false;
      for (const s of allStyles(d)) if (s.basedOn && out.has(s.basedOn) && !out.has(s.id)) (out.add(s.id), (grew = true));
    }
    return out;
  };
  const fillSelects = () => {
    const excluded = own ? descendants(own.id) : new Set();
    basedSel.replaceChildren(new Option(t("scribe.sty.none"), ""));
    for (const s of allStyles(d).filter((x) => x.type === draft.type && !excluded.has(x.id) && !x.latent)) basedSel.add(new Option(styleLabel(s), s.id));
    basedSel.value = draft.basedOn ?? "";
    nextSel.replaceChildren(new Option(t("scribe.sty.same"), ""));
    for (const s of allStyles(d).filter((x) => x.type === "paragraph" && !x.latent && x.id !== draft.id)) nextSel.add(new Option(styleLabel(s), s.id));
    nextSel.value = draft.next && draft.next !== draft.id ? draft.next : "";
    nextSel.disabled = draft.type !== "paragraph";
  };
  fillSelects();
  typeSel.addEventListener("change", () => {
    draft.type = typeSel.value;
    draft.basedOn = draft.type === "paragraph" ? defaultId(d) : null;
    if (draft.type === "character") draft.p = {};
    fillSelects();
    refresh();
  });
  basedSel.addEventListener("change", () => {
    draft.basedOn = basedSel.value || null;
    refresh();
  });
  nextSel.addEventListener("change", () => (draft.next = nextSel.value || null));

  // Quick formatting
  const fontBox = el("input", { type: "text", className: "msd-font" });
  fontBox.setAttribute("list", "msd-fonts");
  const fonts = el("datalist", { id: "msd-fonts" }, ...FONT_NAMES.map((f) => el("option", { value: f })));
  const sizeBox = el("input", { type: "text", className: "msd-size", inputMode: "decimal" });
  sizeBox.setAttribute("list", "msd-sizes");
  const sizes = el("datalist", { id: "msd-sizes" }, ...SIZES.map((s) => el("option", { value: String(s).replace(".", ",") })));
  fontBox.addEventListener("change", () => {
    const v = fontBox.value.trim();
    if (v) setRun([["font", v === inherited().font ? null : { family: v }]]);
  });
  sizeBox.addEventListener("change", () => {
    const v = Math.round(Number(sizeBox.value.replace(",", ".")) * 2) / 2;
    if (v >= 1 && v <= 1638) setRun([["size", v === inherited().size ? null : { pt: v }]]);
    else refresh();
  });
  const quick = (html, tip, run) => {
    const b = el("button", { type: "button", className: "fbtn", title: tip, innerHTML: html });
    b.addEventListener("click", run);
    return b;
  };
  const bBtn = quick(t("fmt.bold.letter") === "B" ? "<b>B</b>" : "<b>G</b>", t("fmt.bold"), () => setRun([["bold", runValues().bold ? null : {}]]));
  const iBtn = quick(t("fmt.bold.letter") === "B" ? "<i>I</i>" : "<i>C</i>", t("fmt.italic"), () => setRun([["italic", runValues().italic ? null : {}]]));
  const uBtn = quick(t("fmt.bold.letter") === "B" ? "<u>U</u>" : "<u>S</u>", t("fmt.underline"), () => setRun([["underline", runValues().underline ? null : { style: "single" }]]));
  const colorBtn = quick('<span class="msd-swatch"></span>', t("fmt.color.tip"), () =>
    popover(colorBtn, (pop) => palette(pop, { autoLabel: t("fmt.color.auto"), onPick: (hex) => setRun([["color", hex ? { hex } : null]]) })),
  );
  const alignBtns = ALIGNS.map((a) => quick(`<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${ICON[a]}"/></svg>`, t(`scribe.pd.align.${a}`), () => setPara({ align: a === (inheritedP().align ?? "left") ? null : a })));
  const lineBtns = [1, 1.5, 2].map((m) => quick(`<span class="msd-line">${String(m).replace(".", ",")}</span>`, t("scribe.pd.line"), () => setPara({ line: Math.round(m * 240), lineRule: "auto" })));
  const step = (k, delta, min = 0) => () => setPara({ [k]: Math.max(min, (resolved().p[k] ?? (k === "after" ? (d.attrs.after ?? 0) : 0)) + delta) });
  const spaceBtns = [
    quick("<span>+¶↑</span>", t("scribe.sty.q.before.more"), step("before", 120)),
    quick("<span>−¶↑</span>", t("scribe.sty.q.before.less"), step("before", -120)),
    quick("<span>→</span>", t("scribe.indent.more"), step("indent", 709)),
    quick("<span>←</span>", t("scribe.indent.less"), step("indent", -709)),
  ];

  const prevGrey = el("div", { className: "pd-grey" }, el("i"), el("i"));
  const sample = el("div", { className: "msd-sample", textContent: t("scribe.sty.sample") });
  const nextGrey = el("div", { className: "pd-grey" }, el("i"), el("i"), el("i"));
  const previewBox = el("div", { className: "msd-preview" }, prevGrey, sample, nextGrey);
  const descr = el("p", { className: "msd-descr" });
  const primary = el("input", { type: "checkbox", checked: Boolean(draft.primary) });
  primary.addEventListener("change", () => (draft.primary = primary.checked));
  const auto = el("input", { type: "checkbox", checked: Boolean(draft.auto) });
  auto.addEventListener("change", () => (draft.auto = auto.checked));
  const scopeDoc = el("input", { type: "radio", name: "msd-scope", checked: true });
  const scopeTpl = el("input", { type: "radio", name: "msd-scope", disabled: true });
  const tplLabel = el("label", { className: "check", title: t("scribe.sty.scope.later") }, scopeTpl, t("scribe.sty.scope.template"));

  function refresh() {
    const v = runValues();
    const p = resolved().p;
    if (document.activeElement !== fontBox) fontBox.value = v.font ?? "";
    if (document.activeElement !== sizeBox) sizeBox.value = String(v.size ?? "").replace(".", ",");
    bBtn.setAttribute("aria-pressed", String(v.bold));
    iBtn.setAttribute("aria-pressed", String(v.italic));
    uBtn.setAttribute("aria-pressed", String(Boolean(v.underline)));
    colorBtn.querySelector(".msd-swatch").style.background = v.color ? `#${v.color}` : "#000";
    ALIGNS.forEach((a, i) => alignBtns[i].setAttribute("aria-pressed", String((p.align ?? "left") === a)));
    const pv = paragraphValuesOf(p);
    [1, 1.5, 2].forEach((m, i) => lineBtns[i].setAttribute("aria-pressed", String(pv.lineRule === "auto" && pv.line === Math.round(m * 240))));
    const s = sample.style;
    Object.assign(s, {
      fontFamily: fontStack(v.font), fontSize: `${Math.min(v.size ?? 11, 22)}pt`, fontWeight: v.bold ? "700" : "400", fontStyle: v.italic ? "italic" : "normal",
      color: v.color ? `#${v.color}` : "", textDecoration: [v.underline ? "underline" : "", v.strike || v.dstrike ? "line-through" : ""].join(" ").trim() || "none",
      textTransform: v.caps ? "uppercase" : "none", fontVariant: v.smallcaps ? "small-caps" : "normal", textAlign: p.align ?? "left",
      marginLeft: `${((p.indent ?? 0) / 15) * 0.45}px`, marginRight: `${((p.right ?? 0) / 15) * 0.45}px`, textIndent: `${((p.first ?? 0) / 15) * 0.45}px`,
      marginTop: `${((p.before ?? 0) / 15) * 0.45}px`, marginBottom: `${((p.after ?? d.attrs.after ?? 0) / 15) * 0.45}px`,
    });
    descr.textContent = describe(fake(), { ...draft, r: fixedR() });
  }
  refresh();

  const formatMenu = (anchor) =>
    popover(anchor, (pop) => {
      pop.classList.add("border-pop");
      const items = [[t("scribe.sty.fmt.font"), () => openFontDialog(fontTarget)]];
      if (draft.type === "paragraph") items.push([t("scribe.sty.fmt.paragraph"), () => openParagraphDialog(paraTarget)], [t("scribe.sty.fmt.tabs"), () => openTabsDialog(paraTarget)]);
      for (const [label, run] of items) {
        const b = el("button", { className: "menu-item", textContent: label });
        b.addEventListener("click", async () => {
          closePop();
          await run();
          refresh();
        });
        pop.append(b);
      }
    });

  const grid = el(
    "div",
    { className: "pd-grid msd-props" },
    el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.sty.name") }), nameBox),
    el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.sty.type") }), typeSel),
    el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.sty.based") }), basedSel),
    el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.sty.nextp") }), nextSel),
  );
  const tools = el(
    "div",
    { className: "msd-tools" },
    el("div", { className: "msd-row" }, fontBox, fonts, sizeBox, sizes, bBtn, iBtn, uBtn, colorBtn),
    el("div", { className: "msd-row" }, ...alignBtns, el("span", { className: "msd-sep" }), ...lineBtns, el("span", { className: "msd-sep" }), ...spaceBtns),
  );
  const body = el(
    "div",
    { className: "msd-body" },
    el("h3", { textContent: t("scribe.sty.props") }),
    grid,
    el("h3", { textContent: t("scribe.sty.formatting") }),
    tools,
    previewBox,
    descr,
    el("div", { className: "msd-checks" }, el("label", { className: "check" }, primary, t("scribe.sty.addgallery")), el("label", { className: "check" }, auto, t("scribe.sty.auto"))),
    el("div", { className: "msd-checks" }, el("label", { className: "check" }, scopeDoc, t("scribe.sty.scope.doc")), tplLabel),
  );
  const button = await sheetDialog({
    title: creating ? t("scribe.sty.new.title") : t("scribe.sty.modify.title"),
    body,
    cls: "fc-dialog sd-dialog msd-dialog",
    buttons: [
      { id: "format", label: `${t("scribe.sty.format")} ▾`, left: true, keep: true, onClick: (h) => formatMenu(h.box.querySelector(".row button")) },
      { id: "cancel", label: t("btn.cancel") },
      {
        id: "ok",
        label: t("btn.ok"),
        primary: true,
        onClick: () => {
          const n = nameBox.value.trim();
          if (!nameBox.disabled && (!n || nameTaken(d, n, own?.id ?? null))) {
            nameBox.focus();
            nameBox.select();
            return false;
          }
          return true;
        },
      },
    ],
  });
  if (button !== "ok") return focus();
  const finalName = nameBox.disabled ? draft.name : nameBox.value.trim();
  if (creating) {
    const { id: _drop, ...rest } = draft;
    return createStyle(finalName, { ...rest, name: finalName, next: draft.type === "paragraph" ? (draft.next ?? null) : null });
  }
  const patch = { name: finalName, basedOn: draft.basedOn, next: draft.type === "paragraph" ? (draft.next || own.id) : null, primary: draft.primary, auto: draft.auto, p: draft.p, r: draft.r };
  change((tr, dd) => tr.setDocAttribute("styles", withStyle(dd, own.id, patch)), `style ${own.id} modified`);
  log.info(`style modified: ${own.id}`);
}

/* ---------- lists: Set Numbering Value, Adjust List Indents, context menu ---------- */

export async function openSetValue() {
  const at = listAt();
  if (!at || at.kind !== "number" || document.querySelector(".overlay")) return;
  const box = el("input", { type: "text", value: "1", inputMode: "numeric" });
  const body = el("div", { className: "sd-apply" }, el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.list.value.label") }), box));
  const valid = () => {
    const v = Number(box.value);
    if (!Number.isInteger(v) || v < 0 || v > 32767) {
      box.focus();
      box.select();
      return false;
    }
    return true;
  };
  const button = await sheetDialog({
    title: t("scribe.list.value.title"),
    body,
    cls: "fc-dialog sd-dialog sd-small",
    buttons: [
      { id: "cancel", label: t("btn.cancel") },
      { id: "ok", label: t("btn.ok"), primary: true, onClick: valid },
    ],
    onOpen: () => box.select(),
  });
  if (button === "ok") restartNumbering(Number(box.value));
  else focus();
}

export async function openAdjustIndents() {
  const lvl = listLevelAt();
  if (!lvl || document.querySelector(".overlay")) return;
  const indent = lvl.indent ?? 720;
  const hanging = lvl.hanging ?? 360;
  const numPos = el("input", { type: "text", value: cm(indent - hanging) });
  const textPos = el("input", { type: "text", value: cm(indent) });
  const suff = el("select");
  for (const k of ["tab", "space", "nothing"]) suff.add(new Option(t(`scribe.list.suff.${k}`), k));
  suff.value = lvl.suff ?? "tab";
  const body = el(
    "div",
    { className: "pd-grid" },
    el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.list.numpos") }), numPos),
    el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.list.textpos") }), textPos),
    el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.list.suff") }), suff),
  );
  const read = (b) => parseLength(b.value, "cm");
  const button = await sheetDialog({
    title: t("scribe.list.adjust.title"),
    body,
    cls: "fc-dialog sd-dialog sd-small",
    buttons: [
      { id: "cancel", label: t("btn.cancel") },
      {
        id: "ok",
        label: t("btn.ok"),
        primary: true,
        onClick: () => {
          for (const b of [numPos, textPos]) {
            const v = read(b);
            if (v === null || v < 0 || v > 31680) {
              b.focus();
              b.select();
              return false;
            }
          }
          return true;
        },
      },
    ],
  });
  if (button !== "ok") return focus();
  const n = read(numPos);
  const tx = read(textPos);
  adjustListLevel({ indent: tx, hanging: tx - n, suff: suff.value });
}

function listContextMenu(e) {
  // The cursor goes where the click is, unless the click is inside the selection
  const view = getView();
  const hit = view.posAtCoords({ left: e.clientX, top: e.clientY });
  const sel = view.state.selection;
  if (hit && (hit.pos < sel.from || hit.pos > sel.to)) view.dispatch(view.state.tr.setSelection(TextSelection.near(view.state.doc.resolve(hit.pos))));
  const at = listAt();
  const table = tableMenuItems();
  const image = imageMenuItems();
  const link = [...fieldMenuItems(), ...linkMenuItems()];
  if (!at && !table.length && !image.length && !link.length) return; // the usual menu elsewhere
  e.preventDefault();
  const items = [
    [t("edit.cut"), () => clipboard("cut")],
    [t("edit.copy"), () => clipboard("copy")],
    [t("edit.paste"), () => clipboard("paste")],
    null,
  ];
  if (at) {
    if (at.kind === "number") items.push([t("scribe.list.restart"), () => restartNumbering(1)], [t("scribe.list.continue"), continueNumbering], [t("scribe.list.value"), openSetValue]);
    items.push([t("scribe.list.adjust"), openAdjustIndents]);
    if (table.length) items.push(null);
  }
  if (link.length) {
    items.push(...link);
    if (image.length || table.length || at) items.push(null);
  }
  if (image.length) {
    items.push(...image);
    if (table.length) items.push(null);
  }
  items.push(...table);
  popover({ x: e.clientX, y: e.clientY }, (pop) => {
    pop.classList.add("border-pop");
    for (const it of items) {
      if (!it) {
        pop.append(el("div", { className: "menu-sep" }));
        continue;
      }
      if (typeof it === "string") {
        pop.append(el("div", { className: "menu-head", textContent: it }));
        continue;
      }
      const b = el("button", { className: "menu-item" });
      b.innerHTML = "<span></span><kbd></kbd>";
      b.firstChild.textContent = it[0];
      b.lastChild.textContent = it[2] ? "✓" : "";
      b.addEventListener("mousedown", (ev) => ev.preventDefault());
      b.addEventListener("click", () => {
        closePop();
        it[1]();
      });
      pop.append(b);
    }
  });
}

/* ---------- setup ---------- */

let pending = 0;
export function initStylesUi() {
  setOpeners({ applyStyles: openApplyStyles, stylesPane: togglePane });
  getView().dom.addEventListener("contextmenu", listContextMenu);
  onChange(() => {
    clearTimeout(pending);
    pending = setTimeout(() => {
      renderGallery();
      renderPane();
    }, 120);
  });
}
