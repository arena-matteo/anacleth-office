// Anacleth Scribe: the interface of stage 7h. Home › Editing (Find, Replace, Go To, Select),
// View › Show (Navigation Pane) and the keys Ctrl+F, Ctrl+H, Ctrl+G / F5.
import { AllSelection, TextSelection } from "../../vendor/prosemirror-state/index.js";
import { t } from "../i18n.js";
import { getView, onChange } from "./doc.js";
import { openFindWindow, setFindView } from "./find.js";
import { breaksNow, pageOfPos, pagesNow, showPage } from "./layout.js";
import { initNav, navShown, outlineOf, toggleNav } from "./nav.js";
import { cmd, group, menu, stack } from "./tableui.js";
import { el, sheetDialog } from "../sheetdlg.js";
import { logger } from "../log.js";
import { addBookmark, bookmarksOf, deleteBookmark, ensureBookmark, followLink, goToBookmark, linkAt, removeLink, setLink, setLinksView, validBookmarkName } from "./links.js";
import { headingsOf } from "./nav.js";
import { UPDATABLE, codesShown, datePictures, evaluate, fieldAt, fieldsPlugin, formatDate, insertField, parseInstr, setFieldsContext, setInstr, toggleCodes, updateFields } from "./fields.js";
import { fileInfo } from "./files.js";
import { afterLayout, pageLabel } from "./layout.js";
import { insertToc, optionsOf, removeToc, setTocContext, tocAt, tocsOf, updateToc } from "./toc.js";
import { sectWidth } from "./tableui.js";
import { FORMATS, closeNote, convertNotes, editingNote, insertNote, nextRef, noteLabel, propsOf, setNoteProps, setNotesContext, showNotes } from "./notes.js";
import { editingPlugins, mainViewOf, notifyListeners, useView } from "./doc.js";
import { docTextStyle } from "./schema.js";
import { schedule } from "./layout.js";

const log = logger("scribe-refs");

const ICONS = {
  find: '<circle cx="10.5" cy="10.5" r="6"/><path d="m15 15 5.5 5.5"/>',
  replace: '<path d="M4 7h11M12 4l3 3-3 3"/><path d="M20 17H9M12 14l-3 3 3 3"/>',
  select: '<path d="M6 3v18M3 6h6M3 18h6"/><path d="M12 8h8M12 12h8M12 16h5"/>',
  link: '<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1"/><path d="M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1"/>',
  bookmark: '<path d="M7 3h10v18l-5-4-5 4z"/>',
  parts: '<rect x="4" y="4" width="16" height="16" rx="1.5"/><path d="M8 9h8M8 13h8M8 17h5"/><path d="M15 16l2 2 3-4" stroke="#2f6fae"/>',
  toc: '<path d="M4 5h10M4 9h14M7 13h11M7 17h11M4 21h14"/><path d="M19 4v3M19 12v1M19 16v1" stroke-dasharray="1 2"/>',
  foot: '<path d="M4 5h16M4 9h16M4 13h10"/><path d="M4 18h6" stroke="#2f6fae"/><path d="M15 12v4" stroke="#2f6fae"/><path d="M13.5 13.5 15 12l1.5 1.5"/>',
  endnote: '<path d="M4 5h16M4 9h16M4 13h16"/><path d="M4 18h6M4 21h4" stroke="#2f6fae"/>',
  next: '<path d="M6 6h9M6 10h9M6 14h5"/><path d="M17 14v6M14 17l3 3 3-3" stroke="#2f6fae"/>',
  shownotes: '<path d="M5 4h14M5 8h14M5 12h8"/><path d="M5 17h14M5 20h9" stroke="#2f6fae"/>',
  update: '<path d="M4 12a8 8 0 0 1 14-5.3M20 12a8 8 0 0 1-14 5.3"/><path d="M18 3v4h-4M6 21v-4h4"/>',
  date: '<rect x="3" y="5" width="18" height="16" rx="1.5"/><path d="M3 10h18M8 3v4M16 3v4"/><path d="M8 14h2M12 14h2M16 14h2M8 17h2M12 17h2"/>',
  nav: '<rect x="3" y="4" width="18" height="16" rx="1.5"/><path d="M9 4v16"/><path d="M5 8h2M5 11h2M5 14h2M12 8h6M12 11h6M12 14h4"/>',
};

/** What the Go To tab needs from the page layout. */
export const goTo = {
  pages: () => Math.max(1, pagesNow().filter((p) => !p.blank).length),
  pageOf: (pos) => pageOfPos(pos),
  outlineOf: (node) => outlineOf(getView().state.doc, node),
  toPage(k) {
    const v = getView();
    const pages = pagesNow();
    const real = pages.map((p, i) => ({ p, i })).filter((x) => !x.p.blank);
    const target = real[Math.max(0, Math.min(k, real.length - 1))]?.i ?? 0;
    const b = breaksNow().find((x) => x.page === target);
    const pos = target === 0 || !b ? 1 : b.pos + (v.state.doc.nodeAt(b.pos)?.isTextblock ? 1 : 0);
    v.dispatch(v.state.tr.setSelection(TextSelection.near(v.state.doc.resolve(Math.min(pos, v.state.doc.content.size)))));
    showPage(target);
    v.focus();
  },
};

const findWin = (tab) => openFindWindow(tab, goTo);

/** Home › Editing. */
export function editingGroup() {
  return group(
    t("scribe.edit.group"),
    stack(
      cmd(ICONS.find, t("scribe.find.find"), (anchor) =>
        menu(anchor, [
          [t("scribe.find.find"), () => toggleNav(true, true), false, "Ctrl+F"],
          [`${t("scribe.find.advanced")}…`, () => findWin("find")],
          [`${t("scribe.goto.title")}…`, () => findWin("goto"), false, "Ctrl+G"],
        ]),
        t("scribe.find.find.tip"),
        true,
      ),
      cmd(ICONS.replace, t("scribe.find.replace"), () => findWin("replace"), `${t("scribe.find.replace")} (Ctrl+H)`, true),
      cmd(ICONS.select, t("scribe.edit.select"), (anchor) =>
        menu(anchor, [
          [t("scribe.edit.selectAll"), () => {
            const v = getView();
            v.dispatch(v.state.tr.setSelection(new AllSelection(v.state.doc)));
            v.focus();
          }, false, "Ctrl+A"],
        ]),
        t("scribe.edit.select"),
        true,
      ),
    ),
  );
}

/** View › Show. */
export function showGroup() {
  const b = cmd(ICONS.nav, t("scribe.nav.title"), () => {
    toggleNav();
    b.setAttribute("aria-pressed", String(navShown()));
  });
  b.setAttribute("aria-pressed", String(navShown()));
  return group(t("scribe.show.group"), b);
}

/* ---------- links and bookmarks ---------- */

const settle = () => new Promise((r) => setTimeout(r, 40));

/** Insert Hyperlink (Ctrl+K, PAG-REF-009): an address, a place in the document or an e-mail. */
export async function openLinkDialog() {
  const v = getView();
  const st = v.state;
  const cur = linkAt(st);
  const sel = st.selection;
  const range = cur ?? { from: sel.from, to: sel.to };
  const shown = st.doc.textBetween(range.from, range.to, " ", "\uFFFC");
  const hasObjects = shown.includes("\uFFFC");
  const href0 = cur?.href ?? "";
  const kind0 = href0.startsWith("#") ? "place" : href0.startsWith("mailto:") ? "mail" : "web";
  const textIn = el("input", { type: "text", value: hasObjects ? t("scribe.link.selectionShown") : shown, disabled: hasObjects });
  const addr = el("input", { type: "text", value: kind0 === "web" ? href0 : "", placeholder: "https://…" });
  const places = el("select", { size: 8, className: "link-places" });
  places.add(new Option(t("scribe.link.top"), "#_top"));
  for (const h of headingsOf(st.doc)) {
    const o = new Option(`${"\u2003".repeat(h.level)}${h.text}`, `@${h.pos}`);
    places.add(o);
  }
  const marks = bookmarksOf(st.doc).filter((b) => !b.hidden);
  if (marks.length) {
    const g = document.createElement("optgroup");
    g.label = t("scribe.link.bookmarks");
    for (const b of marks) g.append(new Option(b.name, `#${b.name}`));
    places.append(g);
  }
  if (kind0 === "place") places.value = href0;
  const mail = el("input", { type: "text", value: kind0 === "mail" ? decodeURIComponent(href0.slice(7).split("?")[0]) : "", placeholder: "nome@esempio.it" });
  const subject = el("input", { type: "text", value: kind0 === "mail" ? decodeURIComponent((/[?&]subject=([^&]*)/.exec(href0) ?? [])[1] ?? "") : "" });
  const tip = el("input", { type: "text", value: cur?.tooltip ?? "" });
  const panes = {
    web: el("div", { className: "link-pane" }, el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.link.address") }), addr)),
    place: el("div", { className: "link-pane" }, el("span", { className: "pg-sub", textContent: t("scribe.link.choosePlace") }), places),
    mail: el("div", { className: "link-pane" }, el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.link.mail") }), mail), el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.link.subject") }), subject)),
  };
  let kind = kind0;
  const side = el("div", { className: "link-kinds" });
  const host = el("div", { className: "link-host" });
  const show = (k) => {
    kind = k;
    side.querySelectorAll("button").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.k === k)));
    host.replaceChildren(panes[k]);
  };
  for (const k of ["web", "place", "mail"]) {
    const b = el("button", { type: "button", textContent: t(`scribe.link.kind.${k}`) });
    b.dataset.k = k;
    b.addEventListener("click", () => show(k));
    side.append(b);
  }
  show(kind0);
  const body = el("div", { className: "link-dialog" }, el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.link.text") }), textIn), el("div", { className: "link-main" }, side, host), el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.link.tip") }), tip));
  const buttons = [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }];
  if (cur) buttons.unshift({ id: "remove", label: t("scribe.link.remove"), left: true });
  const r = await sheetDialog({ title: t(cur ? "scribe.link.edit" : "scribe.link.insert"), body, cls: "fc-dialog link-dlg", buttons, onOpen: () => (kind0 === "web" ? addr : textIn).focus() });
  await settle();
  const view = getView();
  // The selection as it was when the window opened (WebKit moves it when the focus returns)
  if (view.state.doc === st.doc) view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, range.from, range.to)));
  if (r === "remove") return removeLink(view);
  if (r !== "ok") return view.focus();
  let href = "";
  if (kind === "web") {
    href = addr.value.trim();
    if (href && !/^[a-z][\w+.-]*:/i.test(href)) href = /^[\w.+-]+@[\w-]+\./.test(href) ? `mailto:${href}` : `https://${href.replace(/^\/\//, "")}`;
  } else if (kind === "mail") {
    const m = mail.value.trim().replace(/^mailto:/i, "");
    if (m) href = `mailto:${m}${subject.value.trim() ? `?subject=${encodeURIComponent(subject.value.trim())}` : ""}`;
  } else {
    const p = places.value;
    if (p?.startsWith("@")) {
      // A heading: it gets a hidden bookmark to point at
      const tr = view.state.tr;
      const name = ensureBookmark(tr, Number(p.slice(1)), "_Ref");
      view.dispatch(tr);
      href = name ? `#${name}` : "";
    } else if (p) href = p;
  }
  if (!href) return view.focus();
  setLink({ href, text: hasObjects ? null : textIn.value, tooltip: tip.value.trim() || null }, view);
  log.info(`link ${cur ? "changed" : "inserted"}`);
}

/** Bookmark dialog (Ctrl+Shift+F5, PAG-REF-008). */
export async function openBookmarkDialog() {
  const v = getView();
  const name = el("input", { type: "text" });
  const list = el("select", { size: 8, className: "bm-list" });
  const byName = el("input", { type: "radio", name: "bm-sort", checked: true });
  const byPlace = el("input", { type: "radio", name: "bm-sort" });
  const hidden = el("input", { type: "checkbox" });
  const fill = () => {
    let items = bookmarksOf(getView().state.doc).filter((b) => hidden.checked || !b.hidden);
    if (byName.checked) items = items.sort((a, b) => a.name.localeCompare(b.name));
    else items = items.sort((a, b) => a.from - b.from);
    list.replaceChildren(...items.map((b) => new Option(b.name, b.name)));
  };
  list.addEventListener("change", () => {
    name.value = list.value;
    sync();
  });
  [byName, byPlace, hidden].forEach((x) => x.addEventListener("change", fill));
  const hint = el("p", { className: "pg-sub bm-hint" });
  const add = el("button", { type: "button", textContent: t("scribe.bm.add") });
  const del = el("button", { type: "button", textContent: t("scribe.bm.delete") });
  const go = el("button", { type: "button", textContent: t("scribe.goto.go") });
  const sync = () => {
    const n = name.value.trim();
    const ok = validBookmarkName(n);
    add.disabled = !ok;
    hint.textContent = n && !ok ? t("scribe.bm.badName") : "";
    const exists = bookmarksOf(getView().state.doc).some((b) => b.name === n);
    del.disabled = !exists;
    go.disabled = !exists;
  };
  name.addEventListener("input", sync);
  fill();
  sync();
  const body = el(
    "div",
    { className: "bm-dialog" },
    el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.bm.name") }), name),
    hint,
    el("div", { className: "bm-row" }, list, el("div", { className: "bm-btns" }, add, del, go)),
    el("div", { className: "bm-opts" }, el("span", { textContent: t("scribe.bm.sort") }), el("label", { className: "check" }, byName, el("span", { textContent: t("scribe.bm.byName") })), el("label", { className: "check" }, byPlace, el("span", { textContent: t("scribe.bm.byPlace") })), el("label", { className: "check" }, hidden, el("span", { textContent: t("scribe.bm.hidden") }))),
  );
  let handle = null;
  const sel0 = v.state.selection;
  const doc0 = v.state.doc;
  add.addEventListener("click", () => {
    const view = getView();
    if (view.state.doc === doc0) view.dispatch(view.state.tr.setSelection(TextSelection.create(doc0, sel0.from, sel0.to)));
    addBookmark(name.value.trim(), view);
    handle?.done("close");
  });
  del.addEventListener("click", () => {
    deleteBookmark(name.value.trim(), getView());
    name.value = "";
    fill();
    sync();
  });
  go.addEventListener("click", () => goToBookmark(name.value.trim(), getView()));
  await sheetDialog({
    title: t("scribe.bm.title"),
    body,
    cls: "fc-dialog bm-dlg",
    buttons: [{ id: "close", label: t("btn.close"), primary: true }],
    onOpen: (h) => {
      handle = h;
      name.focus();
    },
  });
  await settle();
  v.focus();
}

/* ---------- fields ---------- */

/** Insert › Date and Time: a format of now, as text or as a field that updates. */
export async function openDateDialog() {
  const now = new Date();
  const list = el("select", { size: 12, className: "link-places" });
  for (const p of datePictures()) list.add(new Option(formatDate(now, p), p));
  list.selectedIndex = 0;
  const live = el("input", { type: "checkbox" });
  const body = el("div", { className: "bm-dialog" }, el("span", { className: "pg-sub", textContent: t("scribe.field.formats") }), list, el("label", { className: "check" }, live, el("span", { textContent: t("scribe.field.autoUpdate") })));
  list.addEventListener("dblclick", () => document.querySelector(".dialog .primary")?.click());
  const v = getView();
  const sel0 = v.state.selection;
  const doc0 = v.state.doc;
  const r = await sheetDialog({ title: t("scribe.field.dateTitle"), body, cls: "fc-dialog bm-dlg", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }], onOpen: () => list.focus() });
  await settle();
  const view = getView();
  if (view.state.doc === doc0) view.dispatch(view.state.tr.setSelection(TextSelection.create(doc0, sel0.from, sel0.to)));
  if (r !== "ok") return view.focus();
  const pic = list.value;
  const name = /[Hhms]/.test(pic) && !/[dMy]/.test(pic) ? "TIME" : "DATE";
  insertField(`${name} \\@ "${pic}"`, view, !live.checked);
}

const FIELD_CATS = {
  date: ["DATE", "TIME"],
  info: ["FILENAME", "NUMPAGES", "NUMWORDS", "NUMCHARS"],
  number: ["PAGE", "SECTIONPAGES", "SEQ"],
  refs: ["PAGEREF", "REF"],
};
const NUM_FORMATS = ["", "Arabic", "roman", "ROMAN", "alphabetic", "ALPHABETIC"];

/** Insert › Quick Parts › Field (and Edit Field): a field and its options, or its code. */
export async function openFieldDialog(edit = null) {
  const v = getView();
  const st = v.state;
  const old = edit ? parseInstr(edit.node.attrs.instr) : null;
  const cat = el("select");
  cat.add(new Option(t("scribe.field.cat.all"), "all"));
  for (const k of Object.keys(FIELD_CATS)) cat.add(new Option(t(`scribe.field.cat.${k}`), k));
  const names = el("select", { size: 10, className: "link-places field-names" });
  const desc = el("p", { className: "pg-sub field-desc" });
  const props = el("div", { className: "field-props" });
  const codeBox = el("input", { type: "text", className: "field-code" });
  const keepFmt = el("input", { type: "checkbox", checked: true });
  const preview = el("div", { className: "field-preview" });
  let build = () => "";
  const fillNames = () => {
    const list = cat.value === "all" ? Object.values(FIELD_CATS).flat().sort() : FIELD_CATS[cat.value];
    const cur = names.value;
    names.replaceChildren(...list.map((n) => new Option(n, n)));
    names.value = list.includes(cur) ? cur : list[0];
  };
  const sync = () => {
    const code = build();
    codeBox.value = code;
    const r = evaluate(code, st.doc, st.selection.from);
    preview.textContent = r === null ? "" : `${t("scribe.field.preview")} ${r}`;
  };
  const showProps = () => {
    const n = names.value;
    desc.textContent = t(`scribe.field.desc.${n}`);
    props.replaceChildren();
    const sw = old && old.name === n ? old.sw : {};
    const args = old && old.name === n ? old.args : [];
    if (n === "DATE" || n === "TIME") {
      const list = el("select", { size: 8, className: "link-places" });
      const now = new Date();
      for (const p of datePictures()) list.add(new Option(formatDate(now, p), p));
      list.value = sw["\\@"] ?? (n === "TIME" ? "HH:mm" : datePictures()[0]);
      if (list.selectedIndex < 0 && sw["\\@"]) {
        list.add(new Option(formatDate(now, sw["\\@"]), sw["\\@"]));
        list.value = sw["\\@"];
      }
      props.append(el("span", { textContent: t("scribe.field.dateFormat") }), list);
      list.addEventListener("change", sync);
      build = () => `${n} \\@ "${list.value}"`;
    } else if (n === "PAGEREF" || n === "REF") {
      const bm = el("select");
      for (const b of bookmarksOf(st.doc)) bm.add(new Option(b.name, b.name));
      if (args[0]) bm.value = args[0];
      const link = el("input", { type: "checkbox", checked: Boolean(sw["\\h"]) || !old });
      props.append(el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.field.bookmark") }), bm), el("label", { className: "check" }, link, el("span", { textContent: t("scribe.field.asLink") })));
      if (!bm.options.length) props.append(el("p", { className: "pg-sub", textContent: t("scribe.field.noBookmarks") }));
      bm.addEventListener("change", sync);
      link.addEventListener("change", sync);
      build = () => `${n} ${bm.value || "Segnalibro"}${link.checked ? " \\h" : ""}`;
    } else if (n === "FILENAME") {
      const path = el("input", { type: "checkbox", checked: Boolean(sw["\\p"]) });
      props.append(el("label", { className: "check" }, path, el("span", { textContent: t("scribe.field.withPath") })));
      path.addEventListener("change", sync);
      build = () => `FILENAME${path.checked ? " \\p" : ""}`;
    } else {
      const fmt = el("select");
      for (const f of NUM_FORMATS) fmt.add(new Option(f ? t(`scribe.field.fmt.${f}`) : t("scribe.field.fmt.none"), f));
      fmt.value = (sw["\\*"] ?? []).find((x) => NUM_FORMATS.includes(x)) ?? "";
      props.append(el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.field.format") }), fmt));
      let ident = null;
      if (n === "SEQ") {
        ident = el("input", { type: "text", value: args[0] ?? t("scribe.field.seqDefault") });
        props.append(el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.field.seqId") }), ident));
        ident.addEventListener("input", sync);
      }
      fmt.addEventListener("change", sync);
      build = () => `${n}${ident ? ` ${ident.value.trim().replace(/\s+/g, "_") || "Figura"}` : ""}${fmt.value ? ` \\* ${fmt.value}` : ""}`;
    }
    sync();
  };
  cat.addEventListener("change", () => {
    fillNames();
    showProps();
  });
  names.addEventListener("change", showProps);
  fillNames();
  if (old && Object.values(FIELD_CATS).flat().includes(old.name)) names.value = old.name;
  showProps();
  if (old) codeBox.value = edit.node.attrs.instr.trim();
  const body = el(
    "div",
    { className: "field-dialog" },
    el("div", { className: "field-left" }, el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.field.category") }), cat), el("span", { className: "pg-sub", textContent: t("scribe.field.names") }), names),
    el("div", { className: "field-right" }, props, preview, desc, el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.field.codes") }), codeBox), el("label", { className: "check" }, keepFmt, el("span", { textContent: t("scribe.field.keepFormat") })), el("p", { className: "pg-sub", textContent: t("scribe.field.otherHint") })),
  );
  const sel0 = st.selection;
  const r = await sheetDialog({ title: t(edit ? "scribe.field.edit" : "scribe.field.title"), body, cls: "fc-dialog field-dlg", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  await settle();
  const view = getView();
  if (view.state.doc === st.doc && !edit) view.dispatch(view.state.tr.setSelection(TextSelection.create(st.doc, sel0.from, sel0.to)));
  if (r !== "ok") return view.focus();
  let code = codeBox.value.trim() || build();
  if (keepFmt.checked && !/MERGEFORMAT/i.test(code)) code += " \\* MERGEFORMAT";
  if (edit) setInstr(edit.pos, code, view);
  else insertField(code, view);
}

/** Insert › Text. */
export function textGroup() {
  return group(
    t("scribe.field.textGroup"),
    cmd(ICONS.parts, t("scribe.field.quickParts"), (anchor) => menu(anchor, [[`${t("scribe.field.title")}…`, () => openFieldDialog()]]), t("scribe.field.quickParts")),
    cmd(ICONS.date, t("scribe.field.dateTitle"), () => openDateDialog(), `${t("scribe.field.dateTitle")} (Alt+Maiusc+D)`),
  );
}

/** Right-click entries on a field. */
export function fieldMenuItems() {
  const f = fieldAt(getView().state);
  if (!f) return [];
  return [
    [t("scribe.field.update"), () => updateFields(false)],
    [`${t("scribe.field.edit")}…`, () => openFieldDialog(f)],
    [t("scribe.field.toggleCodes"), () => toggleCodes(), codesShown()],
  ];
}

/* ---------- table of contents ---------- */

const LEADERS = ["dot", "hyphen", "underscore", "none"];

/** Custom Table of Contents: levels, page numbers, leader, links. */
export async function openCustomToc() {
  const v = getView();
  const cur = tocAt(v.state);
  const o = cur ? optionsOf(cur.attrs.instr ?? "") : { from: 1, to: 3, links: true, pages: true };
  const pages = el("input", { type: "checkbox", checked: o.pages });
  const leader = el("select");
  for (const l of LEADERS) leader.add(new Option(t(`scribe.toc.leader.${l}`), l));
  leader.value = "dot";
  const levels = el("input", { type: "number", min: "1", max: "9", value: String(o.to) });
  const links = el("input", { type: "checkbox", checked: o.links });
  const body = el(
    "div",
    { className: "bm-dialog" },
    el("label", { className: "check" }, pages, el("span", { textContent: t("scribe.toc.showPages") })),
    el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.toc.leader") }), leader),
    el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.toc.levels") }), levels),
    el("label", { className: "check" }, links, el("span", { textContent: t("scribe.toc.links") })),
  );
  pages.addEventListener("change", () => (leader.disabled = !pages.checked));
  const sel0 = v.state.selection;
  const doc0 = v.state.doc;
  const r = await sheetDialog({ title: t("scribe.toc.custom"), body, cls: "fc-dialog bm-dlg", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  await settle();
  const view = getView();
  if (view.state.doc === doc0) view.dispatch(view.state.tr.setSelection(TextSelection.create(doc0, sel0.from, sel0.to)));
  if (r !== "ok") return view.focus();
  const opts = { from: 1, to: Math.max(1, Math.min(9, Number(levels.value) || 3)), links: links.checked, pages: pages.checked, leader: leader.value };
  // Replacing the table the cursor is in: an empty paragraph takes its place first
  if (cur) {
    const tr = view.state.tr.replaceWith(cur.from, cur.to, view.state.schema.nodes.paragraph.create());
    view.dispatch(tr.setSelection(TextSelection.near(tr.doc.resolve(cur.from + 1))));
  }
  insertToc("custom", opts, view);
}

/** Update Table of Contents: page numbers only, or the entire table. */
export async function openUpdateToc(id = null) {
  const v = getView();
  const toc = id ? tocsOf(v.state.doc).find((x) => x.id === id) : tocAt(v.state, true);
  if (!toc) return setStatusRef(t("scribe.toc.none"));
  const pagesOnly = el("input", { type: "radio", name: "toc-up", checked: true });
  const entire = el("input", { type: "radio", name: "toc-up" });
  const body = el("div", { className: "bm-dialog" }, el("p", { className: "pg-sub", textContent: t("scribe.toc.updateHow") }), el("label", { className: "check" }, pagesOnly, el("span", { textContent: t("scribe.toc.pagesOnly") })), el("label", { className: "check" }, entire, el("span", { textContent: t("scribe.toc.entire") })));
  const r = await sheetDialog({ title: t("scribe.toc.updateTitle"), body, cls: "fc-dialog bm-dlg", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  await settle();
  if (r !== "ok") return getView().focus();
  updateToc(entire.checked, getView(), toc.id);
}

let setStatusRef = () => {};

/** References › Table of Contents. */
export function tocGroup() {
  return group(
    t("scribe.toc.group"),
    cmd(ICONS.toc, t("scribe.toc.toc"), (anchor) =>
      menu(anchor, [
        t("scribe.toc.builtIn"),
        [t("scribe.toc.auto1"), () => insertToc("auto1")],
        [t("scribe.toc.auto2"), () => insertToc("auto2")],
        null,
        [`${t("scribe.toc.custom")}…`, () => openCustomToc()],
        [t("scribe.toc.remove"), () => removeToc(), false, null, !tocsOf(getView().state.doc).length],
      ]),
      t("scribe.toc.toc"),
    ),
    cmd(ICONS.update, t("scribe.toc.update"), () => openUpdateToc(), t("scribe.toc.update"), true),
  );
}

/* ---------- footnotes and endnotes ---------- */

/** Footnote and Endnote dialog: number format, start, numbering; insert or apply; convert. */
export async function openNotesDialog() {
  const v = mainViewOf();
  const kindFoot = el("input", { type: "radio", name: "note-k", checked: true });
  const kindEnd = el("input", { type: "radio", name: "note-k" });
  const fmt = el("select");
  for (const f of FORMATS) fmt.add(new Option([1, 2, 3].map((n) => noteLabel(n, f)).join(", ") + ", …", f));
  const start = el("input", { type: "number", min: "1", value: "1" });
  const restart = el("select");
  for (const r of ["continuous", "eachSect", "eachPage"]) restart.add(new Option(t(`scribe.note.restart.${r}`), r));
  const load = () => {
    const pr = propsOf(v.state.doc, kindEnd.checked ? "end" : "foot");
    fmt.value = pr.fmt;
    start.value = String(pr.start);
    restart.value = pr.restart;
  };
  kindFoot.addEventListener("change", load);
  kindEnd.addEventListener("change", load);
  load();
  const convert = el("button", { type: "button", textContent: `${t("scribe.note.convert")}…` });
  let handle = null;
  convert.addEventListener("click", async () => {
    handle?.done("convert");
  });
  const body = el(
    "div",
    { className: "bm-dialog note-dialog" },
    el("fieldset", {}, el("legend", { textContent: t("scribe.note.location") }), el("label", { className: "check" }, kindFoot, el("span", { textContent: t("scribe.note.footAt") })), el("label", { className: "check" }, kindEnd, el("span", { textContent: t("scribe.note.endAt") })), convert),
    el("fieldset", {}, el("legend", { textContent: t("scribe.note.format") }), el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.note.numFmt") }), fmt), el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.note.start") }), start), el("label", { className: "fc-field" }, el("span", { textContent: t("scribe.note.numbering") }), restart)),
  );
  const r = await sheetDialog({
    title: t("scribe.note.title"),
    body,
    cls: "fc-dialog bm-dlg",
    buttons: [{ id: "apply", label: t("scribe.note.apply"), left: true }, { id: "cancel", label: t("btn.cancel") }, { id: "insert", label: t("scribe.note.insert"), primary: true }],
    onOpen: (h) => (handle = h),
  });
  await settle();
  const view = mainViewOf();
  if (r === "convert") return openConvertDialog();
  if (r !== "insert" && r !== "apply") return view.focus();
  const kind = kindEnd.checked ? "end" : "foot";
  const pr = { fmt: fmt.value, start: Math.max(1, Number(start.value) || 1), restart: restart.value };
  const cur = propsOf(view.state.doc, kind);
  if (pr.fmt !== cur.fmt || pr.start !== cur.start || pr.restart !== cur.restart) setNoteProps(kind, pr, view);
  if (r === "insert") insertNote(kind, view);
  else view.focus();
}

async function openConvertDialog() {
  const a = el("input", { type: "radio", name: "note-c", checked: true });
  const b = el("input", { type: "radio", name: "note-c" });
  const c = el("input", { type: "radio", name: "note-c" });
  const body = el("div", { className: "bm-dialog" }, el("label", { className: "check" }, a, el("span", { textContent: t("scribe.note.conv.foot") })), el("label", { className: "check" }, b, el("span", { textContent: t("scribe.note.conv.end") })), el("label", { className: "check" }, c, el("span", { textContent: t("scribe.note.conv.swap") })));
  const r = await sheetDialog({ title: t("scribe.note.convert"), body, cls: "fc-dialog bm-dlg", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  await settle();
  if (r !== "ok") return mainViewOf().focus();
  convertNotes(a.checked ? "foot" : b.checked ? "end" : "swap");
}

/** References › Footnotes. */
export function notesGroup() {
  const g = group(
    t("scribe.note.group"),
    cmd(ICONS.foot, t("scribe.note.insertFoot"), () => insertNote("foot"), `${t("scribe.note.insertFoot")} (Ctrl+Alt+F)`),
    stack(
      cmd(ICONS.endnote, t("scribe.note.insertEnd"), () => insertNote("end"), `${t("scribe.note.insertEnd")} (Ctrl+Alt+D)`, true),
      cmd(ICONS.next, t("scribe.note.next"), (anchor) =>
        menu(anchor, [
          [t("scribe.note.nextFoot"), () => nextRef("foot", 1)],
          [t("scribe.note.prevFoot"), () => nextRef("foot", -1)],
          [t("scribe.note.nextEnd"), () => nextRef("end", 1)],
          [t("scribe.note.prevEnd"), () => nextRef("end", -1)],
        ]),
        t("scribe.note.next"),
        true,
      ),
      cmd(ICONS.shownotes, t("scribe.note.show"), () => showNotes(), t("scribe.note.show"), true),
    ),
  );
  // The group's launcher: the Footnote and Endnote dialog
  const launch = el("button", { className: "launch", type: "button", title: t("scribe.note.title") });
  launch.innerHTML = '<svg viewBox="0 0 14 14" aria-hidden="true"><path d="M3 3h6M3 3v6M3 3l7 7M13 13H8M13 13V8"/></svg>';
  launch.addEventListener("mousedown", (e) => e.preventDefault());
  launch.addEventListener("click", () => openNotesDialog());
  g.append(launch);
  return g;
}

/** Insert › Links. */
export function linksGroup() {
  return group(
    t("scribe.link.group"),
    cmd(ICONS.link, t("scribe.link.link"), () => openLinkDialog(), `${t("scribe.link.insert")} (Ctrl+K)`),
    cmd(ICONS.bookmark, t("scribe.bm.bookmark"), () => openBookmarkDialog(), `${t("scribe.bm.title")} (Ctrl+Shift+F5)`),
  );
}

/** Right-click entries when the cursor is in a link. */
export function linkMenuItems() {
  const cur = linkAt(getView().state);
  if (!cur) return [];
  return [
    [`${t("scribe.link.edit")}…`, () => openLinkDialog()],
    [t("scribe.link.open"), () => followLink(cur.href)],
    [t("scribe.link.copy"), () => navigator.clipboard?.writeText(cur.href.replace(/^mailto:/, "")).catch(() => {})],
    [t("scribe.link.remove"), () => removeLink()],
  ];
}

export function initRefsUi(setStatus = () => {}) {
  setFindView(() => getView());
  setLinksView(() => getView(), (msg) => setStatus(msg));
  setStatusRef = setStatus;
  setNotesContext({
    main: () => mainViewOf(),
    editingPlugins: () => editingPlugins(),
    useView: (x) => useView(x),
    notify: (st, changed) => notifyListeners(st, changed),
    schedule: (now) => schedule(now),
    afterLayout: (fn) => afterLayout(fn),
    textStyle: (attrs) => docTextStyle(attrs),
    notice: (msg) => setStatus(msg),
  });
  // A click outside the note being edited goes back to the text
  document.addEventListener("mousedown", (e) => {
    const ed = editingNote();
    if (ed && !ed.holder.contains(e.target) && !e.target.closest?.("#tabs, #groups, .popover, .overlay, .dialog")) closeNote();
  }, true);
  setTocContext(() => getView(), {
    outlineOf: (node) => outlineOf(getView().state.doc, node),
    textWidth: () => sectWidth(),
    afterLayout: (fn) => afterLayout(fn),
    pageOfPos: (pos) => pageOfPos(pos),
    pageLabel: (k) => {
      const p = pagesNow()[k];
      return p ? pageLabel(p.number, p.fmt) : String(k + 1);
    },
    notice: (msg) => setStatus(msg),
    onUpdateClick: (id) => openUpdateToc(id),
  });
  setFieldsContext(() => getView(), {
    notice: (msg) => setStatus(msg),
    fileName: () => fileInfo(),
    pageOfPos: (pos) => pageOfPos(pos),
    pageLabel: (n) => pageLabel(n, null),
    pages: () => Math.max(1, pagesNow().filter((p) => !p.blank).length),
  });
  initNav(() => getView(), onChange);
  document.addEventListener("keydown", (e) => {
    if (!document.querySelector('.view[data-view="scribe"]')?.offsetParent) return;
    if (document.querySelector(".overlay")) return;
    const mod = e.ctrlKey || e.metaKey;
    let fn = null;
    if (mod && !e.shiftKey && !e.altKey && e.code === "KeyF") fn = () => toggleNav(true, true);
    else if (mod && !e.shiftKey && !e.altKey && e.code === "KeyH") fn = () => findWin("replace");
    else if ((mod && !e.shiftKey && !e.altKey && e.code === "KeyG") || (!mod && !e.altKey && !e.shiftKey && e.key === "F5")) fn = () => findWin("goto");
    else if (mod && !e.shiftKey && !e.altKey && e.code === "KeyK") fn = () => openLinkDialog();
    else if (mod && e.shiftKey && !e.altKey && e.key === "F5") fn = () => openBookmarkDialog();
    else if (mod && e.altKey && !e.shiftKey && e.code === "KeyF") fn = () => insertNote("foot");
    else if (mod && e.altKey && !e.shiftKey && e.code === "KeyD") fn = () => insertNote("end");
    if (!fn) return;
    e.preventDefault();
    e.stopPropagation();
    fn();
  }, true);
}
