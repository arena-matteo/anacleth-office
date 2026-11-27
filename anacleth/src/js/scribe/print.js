// Anacleth Scribe: printing and PDF (XCT-PRN-001/002, XCT-PDF-001, stage 7e). The pages are
// taken from the Print Layout view itself: each one is its sheet (with header and footer) plus
// the pieces of text that lie on it, placed where they are on screen. What the preview shows is
// what goes to the printer (system dialog) and into the PDF (WebKit's print engine, print.rs).
import { backend } from "../bridge.js";
import { t } from "../i18n.js";
import { logger } from "../log.js";
import { el } from "../sheetdlg.js";
import { getState, mainViewOf } from "./doc.js";
import { afterLayout, getMode, pageOfPos, pagesNow, schedule, setMode } from "./layout.js";
import { openPageSetup } from "./pagesetup.js";

const log = logger("scribe-print");
let setStatus = () => {};
const MM = 25.4 / 96;

/** Waits for the pages (switching to Print Layout when in Draft). */
function ready() {
  return new Promise((resolve) => {
    if (getMode() === "print" && pagesNow().length) return resolve();
    setMode("print");
    afterLayout(() => resolve());
    schedule(true);
  });
}

/** One page as an element of its own (sizes in CSS pixels). */
function pageElement(k) {
  const p = pagesNow()[k];
  const host = document.getElementById("scribe-pages");
  const pr = host.getBoundingClientRect();
  const sc = pr.width / (parseFloat(host.style.width) || pr.width);
  const page = el("div", { className: "print-page scribe-print-page" });
  page.style.cssText = `position:relative;overflow:hidden;background:#fff;width:${p.g.pw}px;height:${p.g.ph}px`;
  const sheet = document.querySelector(`#scribe-sheets .sheet[data-page="${k}"]`);
  if (sheet) {
    const c = sheet.cloneNode(true);
    Object.assign(c.style, { left: "0px", top: "0px", boxShadow: "none" });
    c.querySelectorAll(".hf-tag").forEach((x) => x.remove());
    page.append(c);
  }
  if (p.blank) return page;
  const root = mainViewOf().dom;
  const text = el("div", { className: "scribe-text print ProseMirror" });
  text.setAttribute("style", root.getAttribute("style") ?? "");
  Object.assign(text.style, { position: "absolute", left: "0px", top: "0px", width: `${p.g.pw}px`, height: `${p.g.ph}px`, padding: "0", margin: "0" });
  for (const child of root.children) {
    if (child.classList.contains("pm-gap")) continue;
    const r = child.getBoundingClientRect();
    const top = (r.top - pr.top) / sc - p.top;
    const bottom = (r.bottom - pr.top) / sc - p.top;
    if (bottom < 0 || top > p.g.ph) continue;
    const c = child.cloneNode(true);
    Object.assign(c.style, { position: "absolute", margin: "0", boxSizing: "border-box", left: `${(r.left - pr.left) / sc - p.x}px`, top: `${top}px`, width: `${r.width / sc}px` });
    text.append(c);
  }
  page.append(text);
  // What the layout draws over the text: repeated table headers, borders of divided rows
  for (const child of host.querySelectorAll(":scope > .pm-overlay > *")) {
    const r = child.getBoundingClientRect();
    const top = (r.top - pr.top) / sc - p.top;
    const bottom = (r.bottom - pr.top) / sc - p.top;
    if (bottom < 0 || top > p.g.ph) continue;
    const c = child.cloneNode(true);
    Object.assign(c.style, { position: "absolute", left: `${(r.left - pr.left) / sc - p.x}px`, top: `${top}px` });
    page.append(c);
  }
  return page;
}

/** The pages to print: "all", "current" or a list such as "1-3, 5". */
function choosePages(scope, range) {
  const n = pagesNow().length;
  if (scope === "current") return [pageOfPos(getState().selection.head)];
  if (scope === "range") {
    const out = new Set();
    for (const part of String(range).split(/[,;]/)) {
      const m = part.trim().match(/^(\d+)\s*(?:-\s*(\d+))?$/);
      if (!m) continue;
      const a = Math.max(1, Number(m[1]));
      const b = Math.min(n, Number(m[2] ?? m[1]));
      for (let i = a; i <= b; i++) out.add(i - 1);
    }
    return [...out].sort((x, y) => x - y);
  }
  return [...Array(n).keys()];
}

/** The paper of the job (the first page's); pages turned the other way are rotated onto it. */
function paperOf(indexes) {
  const p = pagesNow()[indexes[0]];
  return { w: p.g.pw, h: p.g.ph };
}

function fitted(k, paper) {
  const p = pagesNow()[k];
  const inner = pageElement(k);
  const turned = Math.abs(p.g.pw - paper.h) < 1 && Math.abs(p.g.ph - paper.w) < 1 && Math.abs(p.g.pw - p.g.ph) > 1;
  if (!turned) return inner;
  const outer = el("div", { className: "print-page scribe-print-page" });
  outer.style.cssText = `position:relative;overflow:hidden;background:#fff;width:${paper.w}px;height:${paper.h}px`;
  Object.assign(inner.style, { position: "absolute", left: "0", top: "0", transformOrigin: "0 0", transform: `translateY(${p.g.pw}px) rotate(-90deg)` });
  inner.classList.remove("print-page");
  outer.append(inner);
  return outer;
}

let printStyle = null;
async function send(indexes, pdf) {
  if (!indexes.length) {
    setStatus(t("scribe.print.none"), true);
    return false;
  }
  const paper = paperOf(indexes);
  const wmm = paper.w * MM;
  const hmm = paper.h * MM;
  const root = el("div", { id: "print-root" });
  for (const k of indexes) {
    const pg = fitted(k, paper);
    // A hair shorter than the paper: a page exactly as tall spills an empty page after it
    pg.style.width = `${wmm}mm`;
    pg.style.height = `${hmm - 0.5}mm`;
    root.append(pg);
  }
  document.body.append(root);
  if (!printStyle) {
    printStyle = document.createElement("style");
    document.head.append(printStyle);
  }
  printStyle.textContent = `@page { size: ${wmm.toFixed(2)}mm ${hmm.toFixed(2)}mm; margin: 0; }`;
  try {
    return await backend.printPages(pdf, wmm, hmm);
  } finally {
    root.remove();
  }
}

const docName = () => (document.getElementById("doc-name")?.textContent ?? "documento").replace(/ •$/, "").replace(/\.(docx|docm|dotx|dotm|txt)$/i, "");

export async function exportPdf(scope = "all", range = "") {
  await ready();
  const path = await backend.pickPdfFile(`${docName()}.pdf`);
  if (!path) return;
  setStatus(t("print.pdf.working"));
  try {
    const pages = choosePages(scope, range);
    if (await send(pages, path)) {
      setStatus(t("print.pdf.done", { path }));
      log.info(`PDF exported: ${pages.length} page(s)`);
      backend.openFile(path).catch(() => {});
    }
  } catch (e) {
    setStatus(t("print.err", { msg: String(e) }), true);
    log.error(`PDF failed: ${e}`);
  }
}

/* ---------- the print view (File › Print, Ctrl+P) ---------- */

let overlay = null;

export async function openPrintView() {
  if (overlay) return;
  await ready();
  const state = { scope: "all", range: "" };
  overlay = el("div", { className: "print-view" });
  const side = el("aside", { className: "pv-side" });
  const preview = el("div", { className: "pv-preview" });
  const counter = el("span", { className: "pv-count" });
  const close = () => {
    overlay?.remove();
    overlay = null;
    document.removeEventListener("keydown", onKey, true);
    mainViewOf().focus();
  };
  const onKey = (e) => {
    if (document.querySelector(".overlay")) return;
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      close();
    }
  };
  const refresh = () => {
    preview.replaceChildren();
    const pages = choosePages(state.scope, state.range);
    if (!pages.length) preview.append(el("p", { className: "pv-empty", textContent: t("scribe.print.none") }));
    const room = Math.max(200, preview.clientWidth - 48);
    const paper = pages.length ? paperOf(pages) : null;
    for (const k of pages) {
      const pg = fitted(k, paper);
      const w = parseFloat(pg.style.width);
      const h = parseFloat(pg.style.height);
      const z = Math.min(1, room / w);
      const holder = el("div", { className: "pv-page" });
      holder.style.width = `${w * z}px`;
      holder.style.height = `${h * z}px`;
      pg.style.transform = `${pg.style.transform || ""} scale(${z})`;
      pg.style.transformOrigin = "0 0";
      pg.style.position = "absolute";
      holder.append(pg);
      preview.append(holder);
    }
    counter.textContent = t("print.pages", { n: pages.length });
  };
  const printBtn = el("button", { className: "primary pv-print", textContent: t("print.print") });
  printBtn.addEventListener("click", async () => {
    printBtn.disabled = true;
    try {
      const ok = await send(choosePages(state.scope, state.range), null);
      if (ok) setStatus(t("print.sent"));
    } catch (e) {
      setStatus(t("print.err", { msg: String(e) }), true);
    }
    printBtn.disabled = false;
  });
  const pdfBtn = el("button", { textContent: t("print.pdf") });
  pdfBtn.addEventListener("click", () => exportPdf(state.scope, state.range));
  const back = el("button", { className: "pv-back", textContent: `‹ ${t("scribe.print.back")}` });
  back.addEventListener("click", close);
  const scope = el("select", {}, ...[["all", t("scribe.print.all")], ["current", t("scribe.print.current")], ["range", t("scribe.print.range")]].map(([v, x]) => el("option", { value: v, textContent: x })));
  const range = el("input", { type: "text", placeholder: "1-3, 5", disabled: true });
  scope.addEventListener("change", () => {
    state.scope = scope.value;
    range.disabled = scope.value !== "range";
    if (!range.disabled) range.focus();
    refresh();
  });
  range.addEventListener("input", () => {
    state.range = range.value;
    refresh();
  });
  range.addEventListener("keydown", (e) => e.stopPropagation());
  const setupLink = el("button", { className: "pv-link", textContent: t("page.setup") });
  setupLink.addEventListener("click", async () => {
    await openPageSetup();
    afterLayout(refresh);
    schedule(true);
  });
  side.append(
    back,
    el("h2", { textContent: t("print.title") }),
    el("div", { className: "row" }, printBtn, pdfBtn),
    el("label", { className: "pv-field" }, el("span", { textContent: t("scribe.print.pages") }), scope),
    el("label", { className: "pv-field" }, el("span", { textContent: t("scribe.print.rangelabel") }), range),
    el("p", { className: "muted small", textContent: t("scribe.print.hint") }),
    setupLink,
  );
  overlay.append(side, el("section", { className: "pv-right" }, el("div", { className: "pv-bar" }, counter), preview));
  document.body.append(overlay);
  document.addEventListener("keydown", onKey, true);
  refresh();
  printBtn.focus();
  log.info(`print view: ${pagesNow().length} page(s)`);
}

export function initPrint(statusFn) {
  setStatus = statusFn;
}
