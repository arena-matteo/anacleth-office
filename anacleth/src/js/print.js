// Anacleth Table: page setup, printing and PDF (stage 6g: GRD-PGS-001…005/008/009,
// XCT-PRN-001, XCT-PDF-001, GRD-IO-016). The sheets are laid out here as sheets of paper:
// the same pages fill the preview, go to the printer and into the PDF.
import { backend } from "./bridge.js";
import { renderChart } from "./charts.js";
import { markEdited } from "./files.js";
import { closePop, popover } from "./format.js";
import { pickButton, rangeText } from "./formulas.js";
import { language, t } from "./i18n.js";
import { logger } from "./log.js";
import { el, sheetDialog } from "./sheetdlg.js";
import { colName, colPx, fontStack, getRange, rowPx } from "./table.js";

const log = logger("print");
let setStatus = () => {};
const focusGrid = () => document.querySelector(".grid-wrap")?.focus();
const PX_PER_IN = 96;
const MM = PX_PER_IN / 25.4;

export const PAPERS = [
  [9, "A4", 210, 297],
  [8, "A3", 297, 420],
  [11, "A5", 148, 210],
  [13, "B5", 176, 250],
  [1, "Letter", 215.9, 279.4],
  [5, "Legal", 215.9, 355.6],
];
const MARGINS = {
  normal: { left: 0.7, right: 0.7, top: 0.75, bottom: 0.75, headerMargin: 0.3, footerMargin: 0.3 },
  wide: { left: 1, right: 1, top: 1, bottom: 1, headerMargin: 0.5, footerMargin: 0.5 },
  narrow: { left: 0.25, right: 0.25, top: 0.75, bottom: 0.75, headerMargin: 0.3, footerMargin: 0.3 },
};
const FORMAT_COLORS = { black: "#000", blue: "#0000ff", cyan: "#00a0a0", green: "#008000", magenta: "#c000c0", red: "#d00000", white: "#fff", yellow: "#b0a000" };

/** Paper size in px for a setup, turned for landscape. */
function paperPx(setup) {
  const p = PAPERS.find((x) => x[0] === setup.paper) ?? PAPERS[0];
  const [w, h] = [p[2] * MM, p[3] * MM];
  return setup.landscape ? [h, w] : [w, h];
}
const paperMm = (setup) => {
  const p = PAPERS.find((x) => x[0] === setup.paper) ?? PAPERS[0];
  return setup.landscape ? [p[3], p[2]] : [p[2], p[3]];
};
const marginKey = (s) => Object.keys(MARGINS).find((k) => ["left", "right", "top", "bottom"].every((m) => Math.abs(MARGINS[k][m] - s[m]) < 0.01)) ?? "custom";

/* ---------- laying out sheets on pages ---------- */

const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

/** Header/footer text with its codes: { l, c, r } for one page. */
function headerParts(text, ctx) {
  const out = { l: "", c: "", r: "" };
  let sec = "c";
  const now = new Date();
  const loc = language() === "it" ? "it-IT" : "en-US";
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (ch !== "&") {
      out[sec] += ch;
      continue;
    }
    const n = text[i + 1];
    i++;
    if (n === undefined) break;
    const code = n.toUpperCase();
    if (code === "L") sec = "l";
    else if (code === "C") sec = "c";
    else if (code === "R") sec = "r";
    else if (code === "P") out[sec] += String(ctx.page);
    else if (code === "N") out[sec] += String(ctx.pages);
    else if (code === "D") out[sec] += now.toLocaleDateString(loc);
    else if (code === "T") out[sec] += now.toLocaleTimeString(loc, { hour: "2-digit", minute: "2-digit" });
    else if (code === "F") out[sec] += ctx.file;
    else if (code === "Z") out[sec] += ctx.path;
    else if (code === "A") out[sec] += ctx.sheet;
    else if (n === "&") out[sec] += "&";
    else if (n === '"') {
      const end = text.indexOf('"', i + 1);
      i = end < 0 ? text.length : end;
    } else if (/\d/.test(n)) {
      while (/\d/.test(text[i + 1] ?? "")) i++;
    }
    // other codes (bold, underline…) are left out
  }
  return out;
}

/** The look of a cell for print: own style over the table style, with the conditional
 *  formatting's colours and weight. */
function cellStyle(view, tableLook, cf, defFont) {
  const s = { ...(view?.style ?? {}) };
  if (tableLook) {
    for (const k of ["fill", "color"]) if (s[k] == null && tableLook[k]) s[k] = tableLook[k];
    if (tableLook.bold && s.bold == null) s.bold = true;
    if (tableLook.borderBottom && !s.borderBottom) s.borderBottom = { style: tableLook.borderBottom.split(" ")[0], color: tableLook.borderBottom.split(" ")[1] };
    if (tableLook.borderTop && !s.borderTop) s.borderTop = { style: tableLook.borderTop.split(" ")[0], color: tableLook.borderTop.split(" ")[1] };
  }
  if (cf) for (const k of ["bold", "italic", "strike", "color", "fill"]) if (cf[k] != null) s[k] = cf[k];
  const edge = (e) => (e ? `${e.style === "medium" ? 2 : e.style === "thick" ? 3 : 1}px ${e.style === "dashed" ? "dashed" : e.style === "dotted" || e.style === "hair" ? "dotted" : e.style === "double" ? "double" : "solid"} #${e.color ?? "000000"}` : "");
  const css = [];
  css.push(`font-family:${s.font ? fontStack(s.font) : fontStack(defFont[0])}`);
  css.push(`font-size:${s.size ?? defFont[1]}pt`);
  if (s.bold) css.push("font-weight:700");
  if (s.italic) css.push("font-style:italic");
  if (s.underline || s.strike) css.push(`text-decoration:${[s.underline ? "underline" : "", s.strike ? "line-through" : ""].join(" ")}`);
  const color = view?.color ? FORMAT_COLORS[view.color] : s.color ? `#${s.color}` : "";
  if (color) css.push(`color:${color}`);
  if (s.fill) css.push(`background:#${s.fill}`);
  const align = s.hAlign ?? (view?.kind === "number" ? "right" : view?.kind === "bool" || view?.kind === "error" ? "center" : "left");
  css.push(`text-align:${align}`);
  css.push(`vertical-align:${s.vAlign === "center" ? "middle" : s.vAlign ?? "bottom"}`);
  if (s.wrap) css.push("white-space:pre-wrap");
  if (s.borderTop) css.push(`border-top:${edge(s.borderTop)}`);
  if (s.borderBottom) css.push(`border-bottom:${edge(s.borderBottom)}`);
  if (s.borderLeft) css.push(`border-left:${edge(s.borderLeft)}`);
  if (s.borderRight) css.push(`border-right:${edge(s.borderRight)}`);
  return css.join(";");
}

/** Lays one sheet out: returns page elements (full size). `ctx` gives file names and
 *  receives the page counter. */
function layoutSheet(ps, opts, ctx) {
  const { info, update } = ps;
  const setup = info.setup;
  const dims = update.dims;
  const defFont = update.defaultFont ?? ["Calibri", 11];
  const hiddenRow = new Set(dims.rows.filter((r) => r[2]).map((r) => r[0]));
  const hiddenCol = new Set(dims.cols.filter((c) => c[2]).map((c) => c[0]));
  const rowH = (r) => {
    const d = dims.rows.find((x) => x[0] === r);
    return rowPx(d?.[1] ?? dims.defaultRowHeight);
  };
  const colW = (c) => {
    const d = dims.cols.find((x) => x[0] === c);
    return colPx(d?.[1] ?? dims.defaultColWidth);
  };
  const views = new Map(update.cells.map((v) => [`${v.row},${v.col}`, v]));
  const tableLooks = new Map((update.tableCells ?? []).map((v) => [`${v.row},${v.col}`, v]));
  const cfs = new Map((update.cf ?? []).map((v) => [`${v.row},${v.col}`, v]));
  // What to print
  let areas;
  if (opts.selection) {
    const g = getRange();
    areas = [[g.r1, g.c1, g.r2, g.c2]];
  } else if (info.areas.length && !opts.ignoreArea) areas = info.areas;
  else areas = info.used ? [info.used] : [];
  const pages = [];
  let num = setup.firstPage ?? ctx.next;
  const [W, H] = paperPx(setup);
  const pw = W - (setup.left + setup.right) * PX_PER_IN;
  const ph = H - (setup.top + setup.bottom) * PX_PER_IN;
  for (const [ar1, ac1, ar2raw, ac2raw] of areas) {
    const ar2 = Math.min(ar2raw, 1999);
    const ac2 = Math.min(ac2raw, 255);
    const rows = [];
    for (let r = ar1; r <= ar2; r++) if (!hiddenRow.has(r)) rows.push(r);
    const cols = [];
    for (let c = ac1; c <= ac2; c++) if (!hiddenCol.has(c)) cols.push(c);
    if (!rows.length || !cols.length) continue;
    const tRows = info.titleRows ? Array.from({ length: info.titleRows[1] - info.titleRows[0] + 1 }, (_, i) => info.titleRows[0] + i).filter((r) => !hiddenRow.has(r) && r < ar1) : [];
    const tCols = info.titleCols ? Array.from({ length: info.titleCols[1] - info.titleCols[0] + 1 }, (_, i) => info.titleCols[0] + i).filter((c) => !hiddenCol.has(c) && c < ac1) : [];
    // Measure the rows as they lay out (wrapped text grows them)
    const allRows = [...new Set([...tRows, ...rows])];
    const allCols = [...new Set([...tCols, ...cols])];
    const measure = el("table", { className: "print-table" });
    measure.style.cssText = "position:absolute;left:-100000px;top:0;visibility:hidden";
    const cg = el("colgroup");
    for (const c of allCols) cg.append(Object.assign(document.createElement("col"), { style: `width:${colW(c)}px` }));
    measure.append(cg);
    const trOf = new Map();
    for (const r of allRows) {
      const tr = el("tr");
      tr.style.height = `${rowH(r)}px`;
      for (const c of allCols) {
        const k = `${r},${c}`;
        const v = views.get(k);
        const td = document.createElement("td");
        td.setAttribute("style", cellStyle(v, tableLooks.get(k), cfs.get(k), defFont));
        td.textContent = cfs.get(k)?.display ?? v?.display ?? "";
        tr.append(td);
      }
      measure.append(tr);
      trOf.set(r, tr);
    }
    document.body.append(measure);
    const hOf = new Map(allRows.map((r) => [r, Math.max(rowH(r), trOf.get(r).getBoundingClientRect().height)]));
    measure.remove();
    const headW = setup.headings ? 36 : 0;
    const headH = setup.headings ? 18 : 0;
    const tColsW = tCols.reduce((a, c) => a + colW(c), 0);
    const tRowsH = tRows.reduce((a, r) => a + hOf.get(r), 0);
    const totalW = cols.reduce((a, c) => a + colW(c), 0) + tColsW + headW;
    const totalH = rows.reduce((a, r) => a + hOf.get(r), 0) + tRowsH + headH;
    let s = setup.scale / 100;
    if (setup.fit) {
      const [fw, fh] = setup.fit;
      s = Math.min(1, fw ? (fw * pw) / totalW : Infinity, fh ? (fh * ph) / totalH : Infinity);
    }
    // Split columns and rows into pages
    const chunks = (list, size, room) => {
      const out = [];
      let cur = [];
      let used = 0;
      for (const x of list) {
        const w = size(x);
        if (cur.length && used + w > room) {
          out.push(cur);
          cur = [];
          used = 0;
        }
        cur.push(x);
        used += w;
      }
      if (cur.length) out.push(cur);
      return out;
    };
    const colChunks = chunks(cols, colW, pw / s - tColsW - headW);
    const rowChunks = chunks(rows, (r) => hOf.get(r), ph / s - tRowsH - headH);
    const order = [];
    if (setup.overThenDown) for (const rc of rowChunks) for (const cc of colChunks) order.push([rc, cc]);
    else for (const cc of colChunks) for (const rc of rowChunks) order.push([rc, cc]);
    for (const [rc, cc] of order) {
      const pr = [...tRows, ...rc];
      const pc = [...tCols, ...cc];
      const page = el("div", { className: "print-page" });
      page.style.width = `${W}px`;
      page.style.height = `${H}px`;
      const table = el("table", { className: `print-table${setup.gridlines ? " grid-lines" : ""}` });
      const colg = el("colgroup");
      if (setup.headings) colg.append(Object.assign(document.createElement("col"), { style: `width:${headW}px` }));
      for (const c of pc) colg.append(Object.assign(document.createElement("col"), { style: `width:${colW(c)}px` }));
      table.append(colg);
      if (setup.headings) {
        const hr = el("tr", { className: "print-head" });
        hr.append(el("th"));
        for (const c of pc) hr.append(el("th", { textContent: colName(c) }));
        table.append(hr);
      }
      for (const r of pr) {
        const tr = el("tr");
        tr.style.height = `${hOf.get(r)}px`;
        if (setup.headings) tr.append(el("th", { className: "print-rowhead", textContent: String(r + 1) }));
        for (const c of pc) {
          const k = `${r},${c}`;
          const v = views.get(k);
          const td = document.createElement("td");
          td.setAttribute("style", cellStyle(v, tableLooks.get(k), cfs.get(k), defFont));
          td.textContent = cfs.get(k)?.display ?? v?.display ?? "";
          tr.append(td);
        }
        table.append(tr);
      }
      const blockW = (pc.reduce((a, c) => a + colW(c), 0) + headW) * s;
      const blockH = (pr.reduce((a, r) => a + hOf.get(r), 0) + headH) * s;
      const content = el("div", { className: "print-content" });
      const x0 = setup.left * PX_PER_IN + (setup.centerH ? Math.max(0, (pw - blockW) / 2) : 0);
      const y0 = setup.top * PX_PER_IN + (setup.centerV ? Math.max(0, (ph - blockH) / 2) : 0);
      Object.assign(content.style, { left: `${x0}px`, top: `${y0}px`, width: `${pw}px`, height: `${ph}px` });
      const scaler = el("div", { className: "print-scale" });
      scaler.style.transform = `scale(${s})`;
      scaler.append(table);
      // Charts whose top-left corner falls on this page
      // Positions on this page of any column or row (past the page's edge too)
      const colLeft = (c) => {
        let x = headW;
        for (const k of pc) {
          if (k === c) return x;
          x += colW(k);
        }
        for (let k = pc[pc.length - 1] + 1; k < c; k++) if (!hiddenCol.has(k)) x += colW(k);
        return x;
      };
      const rowTop = (r) => {
        let y = headH;
        for (const k of pr) {
          if (k === r) return y;
          y += hOf.get(k);
        }
        for (let k = pr[pr.length - 1] + 1; k < r; k++) if (!hiddenRow.has(k)) y += rowH(k);
        return y;
      };
      for (const ch of update.charts ?? []) {
        const a = ch.anchor;
        if (!cc.includes(a.c1) || !rc.includes(a.r1)) continue;
        const x = colLeft(a.c1) + a.dx1;
        const y = rowTop(a.r1) + a.dy1;
        const w = Math.max(60, colLeft(a.c2) + a.dx2 - x);
        const h = Math.max(40, rowTop(a.r2) + a.dy2 - y);
        const box = el("div", { className: "print-chart" });
        Object.assign(box.style, { left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${h}px` });
        box.innerHTML = `<svg viewBox="0 0 ${w} ${h}" width="${w}" height="${h}">${renderChart(ch, w, h)}</svg>`;
        scaler.append(box);
      }
      content.append(scaler);
      page.append(content);
      pages.push({ page, setup, sheet: ps.name, number: num++ });
    }
  }
  ctx.next = num;
  return pages;
}

/** Every page of the job, with headers and footers filled in. */
export async function buildJob(opts) {
  const data = await backend.tablePrintData(opts.scope === "all");
  const name = document.getElementById("doc-name")?.textContent?.replace(/ •$/, "") ?? "";
  const ctx = { next: 1 };
  const pages = [];
  for (const ps of data) {
    if (opts.setup && ps.id === opts.setupFor) ps.info.setup = { ...opts.setup };
    pages.push(...layoutSheet(ps, { ...opts, selection: opts.scope === "selection" }, ctx));
  }
  const total = pages.length;
  pages.forEach((p, i) => {
    const s = p.setup;
    const fill = (text, top) => {
      if (!text) return;
      const parts = headerParts(text, { page: p.number, pages: total, sheet: p.sheet, file: name, path: name });
      const bar = el("div", { className: "print-hf" });
      Object.assign(bar.style, { left: `${s.left * PX_PER_IN}px`, right: `${s.right * PX_PER_IN}px`, [top ? "top" : "bottom"]: `${(top ? s.headerMargin : s.footerMargin) * PX_PER_IN}px` });
      bar.innerHTML = `<span class="l">${esc(parts.l)}</span><span class="c">${esc(parts.c)}</span><span class="r">${esc(parts.r)}</span>`;
      p.page.append(bar);
    };
    fill(s.header, true);
    fill(s.footer, false);
    p.page.dataset.index = String(i + 1);
  });
  return { pages, data };
}

/* ---------- print and PDF ---------- */

let printStyle = null;
/** Puts the pages where the print engine sees them; returns the paper (mm) and a function
 *  that takes them away again. */
export function preparePrint(job) {
  const first = job.pages[0].setup;
  const [wmm, hmm] = paperMm(first);
  const root = el("div", { id: "print-root" });
  for (const p of job.pages) {
    const page = p.page.cloneNode(true);
    // A hair shorter than the paper: a page exactly as tall spills an empty page after it
    page.style.width = `${wmm}mm`;
    page.style.height = `${hmm - 0.5}mm`;
    root.append(page);
  }
  document.body.append(root);
  if (!printStyle) {
    printStyle = document.createElement("style");
    document.head.append(printStyle);
  }
  printStyle.textContent = `@page { size: ${wmm}mm ${hmm}mm; margin: 0; }`;
  return { wmm, hmm, done: () => root.remove() };
}

/** Prints the job (pdf = null: system dialog) or writes it to a PDF file. */
async function sendPages(job, pdf) {
  if (!job.pages.length) {
    setStatus(t("print.empty"), true);
    return false;
  }
  const { wmm, hmm, done } = preparePrint(job);
  try {
    return await backend.printPages(pdf, wmm, hmm);
  } finally {
    done();
  }
}

export async function exportPdf(opts = { scope: "active" }) {
  const name = (document.getElementById("doc-name")?.textContent ?? "documento").replace(/ •$/, "").replace(/\.(xlsx|csv)$/i, "");
  const path = await backend.pickPdfFile(`${name}.pdf`);
  if (!path) return;
  setStatus(t("print.pdf.working"));
  try {
    const job = await buildJob(opts);
    const ok = await sendPages(job, path);
    if (ok) {
      setStatus(t("print.pdf.done", { path }));
      log.info(`PDF exported: ${job.pages.length} page(s)`);
      backend.openFile(path).catch(() => {});
    }
  } catch (e) {
    setStatus(t("print.err", { msg: String(e) }), true);
  }
}

/* ---------- the print view (XCT-PRN-001) ---------- */

let view = null;

export async function openPrintView() {
  if (view) return;
  const info = await backend.tablePageInfo(null);
  const state = { scope: "active", ignoreArea: false, setup: { ...info.info.setup }, setupFor: info.id };
  const overlay = el("div", { className: "print-view" });
  const side = el("aside", { className: "pv-side" });
  const preview = el("div", { className: "pv-preview" });
  const counter = el("span", { className: "pv-count" });
  const close = () => {
    overlay.remove();
    view = null;
    document.removeEventListener("keydown", onKey, true);
    focusGrid();
  };
  const onKey = (e) => {
    if (document.querySelector(".overlay")) return;
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      close();
    }
  };
  let timer = null;
  let job = null;
  const refresh = async () => {
    job = await buildJob(state);
    preview.replaceChildren();
    if (!job.pages.length) preview.append(el("p", { className: "pv-empty", textContent: t("print.empty") }));
    const room = Math.max(200, preview.clientWidth - 48);
    for (const p of job.pages) {
      const w = parseFloat(p.page.style.width);
      const z = Math.min(1, room / w);
      const holder = el("div", { className: "pv-page" });
      holder.style.width = `${w * z}px`;
      holder.style.height = `${parseFloat(p.page.style.height) * z}px`;
      const inner = p.page.cloneNode(true);
      inner.style.transform = `scale(${z})`;
      inner.style.transformOrigin = "0 0";
      holder.append(inner);
      preview.append(holder);
    }
    counter.textContent = t("print.pages", { n: job.pages.length });
  };
  const changed = () => {
    clearTimeout(timer);
    timer = setTimeout(async () => {
      await backend.tablePageSet(state.setupFor, state.setup).catch(() => {});
      markEdited();
      refresh();
    }, 150);
  };
  const select = (label, options, value, on) => {
    const s = el("select", {}, ...options.map(([v, text]) => el("option", { value: String(v), textContent: text })));
    s.value = String(value);
    s.addEventListener("change", () => on(s.value));
    return el("label", { className: "pv-field" }, el("span", { textContent: label }), s);
  };
  const printBtn = el("button", { className: "primary pv-print", textContent: t("print.print") });
  printBtn.addEventListener("click", async () => {
    printBtn.disabled = true;
    try {
      const ok = await sendPages(job ?? (await buildJob(state)), null);
      if (ok) setStatus(t("print.sent"));
    } catch (e) {
      setStatus(t("print.err", { msg: String(e) }), true);
    }
    printBtn.disabled = false;
  });
  const pdfBtn = el("button", { textContent: t("print.pdf") });
  pdfBtn.addEventListener("click", () => exportPdf(state));
  const back = el("button", { className: "pv-back", textContent: `‹ ${t("print.back")}` });
  back.addEventListener("click", close);
  const fit = state.setup.fit;
  const fitValue = !fit ? (state.setup.scale === 100 ? "none" : "custom") : fit[0] === 1 && fit[1] === 1 ? "page" : fit[0] === 1 && fit[1] === 0 ? "cols" : fit[0] === 0 && fit[1] === 1 ? "rows" : "custom";
  const ignore = el("input", { type: "checkbox" });
  ignore.addEventListener("change", () => {
    state.ignoreArea = ignore.checked;
    refresh();
  });
  side.append(
    back,
    el("h2", { textContent: t("print.title") }),
    el("div", { className: "row" }, printBtn, pdfBtn),
    select(t("print.scope"), [["active", t("print.scope.active")], ["all", t("print.scope.all")], ["selection", t("print.scope.selection")]], state.scope, (v) => {
      state.scope = v;
      refresh();
    }),
    el("label", { className: "check" }, ignore, el("span", { textContent: t("print.ignorearea") })),
    select(t("page.orientation"), [["0", t("page.portrait")], ["1", t("page.landscape")]], state.setup.landscape ? "1" : "0", (v) => {
      state.setup.landscape = v === "1";
      changed();
    }),
    select(t("page.paper"), PAPERS.map((p) => [p[0], `${p[1]} (${p[2]} × ${p[3]} mm)`]), state.setup.paper, (v) => {
      state.setup.paper = Number(v);
      changed();
    }),
    select(t("page.margins"), [["normal", t("page.margins.normal")], ["wide", t("page.margins.wide")], ["narrow", t("page.margins.narrow")], ["custom", t("page.margins.custom")]], marginKey(state.setup), (v) => {
      if (MARGINS[v]) Object.assign(state.setup, MARGINS[v]);
      changed();
    }),
    select(t("page.scaling"), [["none", t("page.fit.none")], ["page", t("page.fit.page")], ["cols", t("page.fit.cols")], ["rows", t("page.fit.rows")], ["custom", t("page.fit.custom")]], fitValue, (v) => {
      state.setup.fit = v === "page" ? [1, 1] : v === "cols" ? [1, 0] : v === "rows" ? [0, 1] : null;
      if (v === "none") state.setup.scale = 100;
      if (v === "custom") {
        openPageSetup(state.setupFor).then(async () => {
          state.setup = { ...(await backend.tablePageInfo(state.setupFor)).info.setup };
          refresh();
        });
        return;
      }
      changed();
    }),
  );
  const setupLink = el("button", { className: "pv-link", textContent: t("page.setup") });
  setupLink.addEventListener("click", async () => {
    await openPageSetup(state.setupFor);
    const fresh = await backend.tablePageInfo(state.setupFor);
    state.setup = { ...fresh.info.setup };
    refresh();
  });
  side.append(setupLink);
  const right = el("section", { className: "pv-right" }, el("div", { className: "pv-bar" }, counter), preview);
  overlay.append(side, right);
  document.body.append(overlay);
  document.addEventListener("keydown", onKey, true);
  view = overlay;
  refresh();
  printBtn.focus();
}

/* ---------- Page Setup dialog (GRD-PGS-001…005, 008) ---------- */

const HF_PRESETS = ["", "&C&P", "&CPagina &P di &N", "&C&A", "&C&F", "&L&F&R&D", "&L&A&RPagina &P"];

export async function openPageSetup(id = null) {
  const info = await backend.tablePageInfo(id);
  const s = { ...info.info.setup };
  let handle = null;
  const num = (v, step = 0.1) => el("input", { type: "number", value: String(v), step: String(step), min: "0" });
  const cm = (inch) => Math.round(inch * 2.54 * 100) / 100;
  const field = (label, x) => el("label", { className: "nm-field" }, el("span", { textContent: label }), x);
  // Page
  const portrait = el("input", { type: "radio", name: "pg-or", checked: !s.landscape });
  const landscape = el("input", { type: "radio", name: "pg-or", checked: s.landscape });
  const adjust = el("input", { type: "radio", name: "pg-fit", checked: !s.fit });
  const fitR = el("input", { type: "radio", name: "pg-fit", checked: Boolean(s.fit) });
  const scale = num(s.scale, 5);
  const fitW = el("input", { type: "number", min: "0", value: String(s.fit?.[0] ?? 1) });
  const fitH = el("input", { type: "number", min: "0", value: String(s.fit?.[1] ?? 1) });
  const paper = el("select", {}, ...PAPERS.map((p) => el("option", { value: String(p[0]), textContent: `${p[1]} (${p[2]} × ${p[3]} mm)` })));
  paper.value = String(s.paper);
  const firstPage = el("input", { type: "text", value: s.firstPage == null ? t("page.auto") : String(s.firstPage) });
  const pagePane = el(
    "div",
    { className: "val-pane" },
    el("h3", { textContent: t("page.orientation") }),
    el("div", { className: "flt-join" }, el("label", { className: "check" }, portrait, el("span", { textContent: t("page.portrait") })), el("label", { className: "check" }, landscape, el("span", { textContent: t("page.landscape") }))),
    el("h3", { textContent: t("page.scaling") }),
    el("label", { className: "check" }, adjust, el("span", { textContent: t("page.adjust") }), scale, el("span", { textContent: "%" })),
    el("label", { className: "check" }, fitR, el("span", { textContent: t("page.fitto") }), fitW, el("span", { textContent: t("page.wide") }), fitH, el("span", { textContent: t("page.tall") })),
    el("p", { className: "muted small", textContent: t("page.fit.hint") }),
    field(t("page.paper"), paper),
    field(t("page.firstpage"), firstPage),
  );
  // Margins (centimetres in the dialog, inches in the file)
  const m = {};
  for (const k of ["top", "bottom", "left", "right", "headerMargin", "footerMargin"]) m[k] = num(cm(s[k]), 0.1);
  const centerH = el("input", { type: "checkbox", checked: s.centerH });
  const centerV = el("input", { type: "checkbox", checked: s.centerV });
  const marginsPane = el(
    "div",
    { className: "val-pane hidden" },
    el("div", { className: "pg-margins" }, ...["top", "bottom", "left", "right", "headerMargin", "footerMargin"].map((k) => field(t(`page.m.${k}`), m[k]))),
    el("h3", { textContent: t("page.center") }),
    el("label", { className: "check" }, centerH, el("span", { textContent: t("page.center.h") })),
    el("label", { className: "check" }, centerV, el("span", { textContent: t("page.center.v") })),
  );
  // Header and footer
  const hfSelect = (value) => {
    const sel = el("select", {}, ...HF_PRESETS.map((p) => el("option", { value: p, textContent: p ? headerPreview(p) : t("page.hf.none") })));
    if (!HF_PRESETS.includes(value)) sel.append(el("option", { value, textContent: headerPreview(value) }));
    sel.value = value;
    return sel;
  };
  const header = hfSelect(s.header);
  const footer = hfSelect(s.footer);
  const headerText = el("input", { type: "text", value: s.header, spellcheck: false });
  const footerText = el("input", { type: "text", value: s.footer, spellcheck: false });
  header.addEventListener("change", () => (headerText.value = header.value));
  footer.addEventListener("change", () => (footerText.value = footer.value));
  const hfPane = el(
    "div",
    { className: "val-pane hidden" },
    field(t("page.header"), header),
    field(t("page.custom"), headerText),
    field(t("page.footer"), footer),
    field(t("page.custom"), footerText),
    el("p", { className: "muted small", textContent: t("page.hf.hint") }),
  );
  // Sheet
  const area = el("input", { type: "text", value: info.info.areaText, spellcheck: false });
  const titleRows = el("input", { type: "text", value: info.info.titleRows ? `$${info.info.titleRows[0] + 1}:$${info.info.titleRows[1] + 1}` : "", spellcheck: false });
  const titleCols = el("input", { type: "text", value: info.info.titleCols ? `$${colName(info.info.titleCols[0])}:$${colName(info.info.titleCols[1])}` : "", spellcheck: false });
  const gridlines = el("input", { type: "checkbox", checked: s.gridlines });
  const headings = el("input", { type: "checkbox", checked: s.headings });
  const overDown = el("input", { type: "radio", name: "pg-order", checked: !s.overThenDown });
  const overThen = el("input", { type: "radio", name: "pg-order", checked: s.overThenDown });
  const sheetPane = el(
    "div",
    { className: "val-pane hidden" },
    field(t("page.area"), el("span", { className: "fa-field" }, area, pickButton(area, () => handle, { absolute: true }))),
    el("h3", { textContent: t("page.titles") }),
    field(t("page.titles.rows"), el("span", { className: "fa-field" }, titleRows)),
    field(t("page.titles.cols"), el("span", { className: "fa-field" }, titleCols)),
    el("h3", { textContent: t("page.print") }),
    el("label", { className: "check" }, gridlines, el("span", { textContent: t("page.gridlines") })),
    el("label", { className: "check" }, headings, el("span", { textContent: t("page.headings") })),
    el("h3", { textContent: t("page.order") }),
    el("label", { className: "check" }, overDown, el("span", { textContent: t("page.order.down") })),
    el("label", { className: "check" }, overThen, el("span", { textContent: t("page.order.over") })),
  );
  const panes = [pagePane, marginsPane, hfPane, sheetPane];
  const tabs = el("div", { className: "fc-tabs" });
  ["page.tab.page", "page.tab.margins", "page.tab.hf", "page.tab.sheet"].forEach((k, i) => {
    const b = el("button", { className: "fc-tab", type: "button", textContent: t(k) });
    b.setAttribute("aria-selected", String(i === 0));
    b.addEventListener("click", () => {
      tabs.querySelectorAll(".fc-tab").forEach((x, j) => x.setAttribute("aria-selected", String(i === j)));
      panes.forEach((p, j) => p.classList.toggle("hidden", i !== j));
    });
    tabs.append(b);
  });
  const err = el("p", { className: "error small" });
  const body = el("div", { className: "val-body" }, tabs, ...panes, err);
  let saved = false;
  await sheetDialog({
    title: t("page.setup.title", { name: info.name }),
    body,
    cls: "val-dialog",
    onOpen: (h) => (handle = h),
    buttons: [
      { id: "cancel", label: t("btn.cancel") },
      {
        id: "ok",
        label: t("btn.ok"),
        primary: true,
        keep: true,
        onClick: (h) => {
          const inch = (x) => Math.max(0, Number(String(x.value).replace(",", ".")) || 0) / 2.54;
          const fp = parseInt(firstPage.value, 10);
          const next = {
            ...s,
            landscape: landscape.checked,
            paper: Number(paper.value),
            scale: Math.max(10, Math.min(400, parseInt(scale.value, 10) || 100)),
            fit: fitR.checked ? [Math.max(0, parseInt(fitW.value, 10) || 0), Math.max(0, parseInt(fitH.value, 10) || 0)] : null,
            firstPage: Number.isFinite(fp) && fp > 0 ? fp : null,
            top: inch(m.top),
            bottom: inch(m.bottom),
            left: inch(m.left),
            right: inch(m.right),
            headerMargin: inch(m.headerMargin),
            footerMargin: inch(m.footerMargin),
            centerH: centerH.checked,
            centerV: centerV.checked,
            header: headerText.value,
            footer: footerText.value,
            gridlines: gridlines.checked,
            headings: headings.checked,
            overThenDown: overThen.checked,
          };
          (async () => {
            try {
              await backend.tablePageSet(info.id, next);
              await backend.tablePrintArea(info.id, area.value.trim() ? "set" : "clear", area.value);
              await backend.tablePrintTitles(info.id, titleRows.value, titleCols.value);
              markEdited();
              saved = true;
              h.done("ok");
            } catch (e) {
              err.textContent = String(e) === "REF" ? t("page.err.ref") : String(e);
            }
          })();
        },
      },
    ],
  });
  focusGrid();
  return saved;
}

function headerPreview(code) {
  const p = headerParts(code, { page: 1, pages: 3, sheet: t("page.hf.sheet"), file: t("page.hf.file"), path: t("page.hf.file") });
  return [p.l, p.c, p.r].filter(Boolean).join("   ·   ");
}

/* ---------- Page Layout tab ---------- */

const ICONS = {
  margins: '<rect x="5" y="3" width="14" height="18" rx="1"/><path d="M8 3v18M16 3v18M5 7h14M5 17h14" stroke-dasharray="1.5 1.5"/>',
  orientation: '<rect x="4" y="7" width="16" height="11" rx="1"/><path d="M8 3h8v4" />',
  size: '<rect x="6" y="3" width="12" height="18" rx="1"/><path d="M9 7h6M9 11h6"/>',
  area: '<rect x="4" y="4" width="16" height="16" rx="1" stroke-dasharray="2 2"/><path d="M8 9h8M8 13h5"/>',
  titles: '<rect x="4" y="4" width="16" height="16" rx="1"/><path d="M4 8h16" stroke-width="2.5"/>',
  setup: '<rect x="5" y="3" width="14" height="18" rx="1"/><circle cx="12" cy="12" r="3"/><path d="M12 7v2M12 15v2M7 12h2M15 12h2"/>',
  print: '<rect x="6" y="3" width="12" height="6"/><rect x="3" y="9" width="18" height="8" rx="1.5"/><rect x="7" y="14" width="10" height="7"/>',
  pdf: '<path d="M7 3h7l4 4v14H7z M14 3v4h4"/><path d="M9.5 16v-4h1.5a1.2 1.2 0 0 1 0 2.4H9.5"/>',
  info: '<circle cx="12" cy="12" r="8.5"/><path d="M12 11v6M12 7.5v.5"/>',
};

function cmd(icon, label, fn, small = false) {
  const b = el("button", { className: small ? "cmd small" : "cmd" });
  b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${ICONS[icon]}</svg><span></span>`;
  b.querySelector("span").textContent = label;
  b.title = label;
  b.addEventListener("mousedown", (e) => e.preventDefault());
  b.addEventListener("click", (e) => fn(e.currentTarget));
  return b;
}

function group(label, ...kids) {
  const g = el("div", { className: "group" });
  g.append(el("div", { className: "cmds" }, ...kids), el("span", { className: "label", textContent: label }));
  return g;
}

async function patchSetup(change) {
  const info = await backend.tablePageInfo(null);
  const next = { ...info.info.setup, ...change(info.info.setup) };
  await backend.tablePageSet(info.id, next);
  markEdited();
  setStatus(t("page.saved"));
}

function choiceMenu(anchor, items) {
  popover(anchor, (pop) => {
    pop.classList.add("border-pop");
    for (const [label, fn, on] of items) {
      const x = el("button", { className: "menu-item" });
      x.innerHTML = "<span></span><kbd></kbd>";
      x.firstChild.textContent = label;
      x.lastChild.textContent = on ? "✓" : "";
      x.addEventListener("click", () => {
        closePop();
        fn();
      });
      pop.append(x);
    }
  });
}

/** Page Layout › Page Setup, Scale to Fit, Sheet Options. */
export function pageLayoutGroups() {
  const margins = cmd("margins", t("page.margins"), async (b) => {
    const s = (await backend.tablePageInfo(null)).info.setup;
    const k = marginKey(s);
    choiceMenu(b, [
      [t("page.margins.normal"), () => patchSetup(() => MARGINS.normal), k === "normal"],
      [t("page.margins.wide"), () => patchSetup(() => MARGINS.wide), k === "wide"],
      [t("page.margins.narrow"), () => patchSetup(() => MARGINS.narrow), k === "narrow"],
      [t("page.margins.customdlg"), () => openPageSetup(), k === "custom"],
    ]);
  });
  const orientation = cmd("orientation", t("page.orientation"), async (b) => {
    const s = (await backend.tablePageInfo(null)).info.setup;
    choiceMenu(b, [
      [t("page.portrait"), () => patchSetup(() => ({ landscape: false })), !s.landscape],
      [t("page.landscape"), () => patchSetup(() => ({ landscape: true })), s.landscape],
    ]);
  });
  const size = cmd("size", t("page.paper"), async (b) => {
    const s = (await backend.tablePageInfo(null)).info.setup;
    choiceMenu(b, PAPERS.map((p) => [`${p[1]}  ${p[2]} × ${p[3]} mm`, () => patchSetup(() => ({ paper: p[0] })), s.paper === p[0]]));
  });
  const area = cmd("area", t("page.area"), (b) =>
    choiceMenu(b, [
      [t("page.area.set"), async () => {
        const info = await backend.tablePageInfo(null);
        await backend.tablePrintArea(info.id, "set", rangeText(getRange(), { absolute: true }));
        markEdited();
        setStatus(t("page.area.done", { range: rangeText(getRange()) }));
      }],
      [t("page.area.add"), async () => {
        const info = await backend.tablePageInfo(null);
        await backend.tablePrintArea(info.id, "add", rangeText(getRange(), { absolute: true }));
        markEdited();
        setStatus(t("page.area.done", { range: rangeText(getRange()) }));
      }],
      [t("page.area.clear"), async () => {
        const info = await backend.tablePageInfo(null);
        await backend.tablePrintArea(info.id, "clear", "");
        markEdited();
        setStatus(t("page.area.cleared"));
      }],
    ]),
  );
  const titles = cmd("titles", t("page.titles"), () => openPageSetup().then(() => {}), true);
  const setup = cmd("setup", t("page.setup"), () => openPageSetup(), true);
  const fitMenu = (which) => async (b) => {
    const s = (await backend.tablePageInfo(null)).info.setup;
    const cur = s.fit ? s.fit[which] : 0;
    choiceMenu(b, [
      [t("page.fit.auto"), () => patchSetup((x) => {
        const f = [...(x.fit ?? [0, 0])];
        f[which] = 0;
        return { fit: f[0] || f[1] ? f : null };
      }), !s.fit || cur === 0],
      ...[1, 2, 3].map((n) => [t("page.fit.n", { n }), () => patchSetup((x) => {
        const f = [...(x.fit ?? [0, 0])];
        f[which] = n;
        return { fit: f };
      }), Boolean(s.fit) && cur === n]),
    ]);
  };
  const scaleBox = el("input", { type: "number", className: "pg-scale", min: "10", max: "400", step: "5" });
  backend.tablePageInfo(null).then((i) => (scaleBox.value = String(i.info.setup.scale))).catch(() => {});
  scaleBox.addEventListener("keydown", (e) => e.stopPropagation());
  scaleBox.addEventListener("change", () => patchSetup(() => ({ scale: Math.max(10, Math.min(400, parseInt(scaleBox.value, 10) || 100)), fit: null })));
  const fit = el(
    "div",
    { className: "stack" },
    cmd("size", t("page.width"), fitMenu(0), true),
    cmd("size", t("page.height"), fitMenu(1), true),
    el("label", { className: "pg-scale-row" }, el("span", { textContent: t("page.scale") }), scaleBox, el("span", { textContent: "%" })),
  );
  const opt = (key, label) => {
    const x = el("input", { type: "checkbox" });
    backend.tablePageInfo(null).then((i) => (x.checked = Boolean(i.info.setup[key]))).catch(() => {});
    x.addEventListener("change", () => patchSetup(() => ({ [key]: x.checked })));
    return el("label", { className: "tbl-check" }, x, el("span", { textContent: label }));
  };
  return [
    group(t("group.pagesetup"), margins, orientation, size, area, el("div", { className: "stack" }, titles, setup)),
    group(t("group.scale"), fit),
    group(t("group.sheetoptions"), el("div", { className: "tbl-options one" }, opt("gridlines", t("page.gridlines")), opt("headings", t("page.headings")))),
  ];
}

/* ---------- document properties (GRD-IO-016) ---------- */

export async function openProperties() {
  const p = await backend.docPropsGet();
  const input = (v) => el("input", { type: "text", value: v ?? "" });
  const f = { title: input(p.title), subject: input(p.subject), creator: input(p.creator), keywords: input(p.keywords), category: input(p.category) };
  const desc = el("textarea", { rows: 3, value: p.description ?? "" });
  const date = (s) => {
    if (!s) return "—";
    const d = new Date(s);
    return Number.isNaN(d.getTime()) ? s : d.toLocaleString(language() === "it" ? "it-IT" : "en-US");
  };
  const field = (label, x) => el("label", { className: "nm-field" }, el("span", { textContent: label }), x);
  const body = el(
    "div",
    { className: "nm-body" },
    field(t("props.title"), f.title),
    field(t("props.subject"), f.subject),
    field(t("props.creator"), f.creator),
    field(t("props.keywords"), f.keywords),
    field(t("props.category"), f.category),
    field(t("props.description"), desc),
    el("p", { className: "muted small", textContent: `${t("props.created")}: ${date(p.created)}   ·   ${t("props.modified")}: ${date(p.modified)}${p.lastModifiedBy ? `   ·   ${t("props.by")} ${p.lastModifiedBy}` : ""}` }),
  );
  const r = await sheetDialog({ title: t("props.dialog"), body, cls: "nm-dialog", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  if (r === "ok") {
    await backend.docPropsSet({ ...p, title: f.title.value, subject: f.subject.value, creator: f.creator.value, keywords: f.keywords.value, category: f.category.value, description: desc.value });
    markEdited();
    setStatus(t("props.saved"));
  }
  focusGrid();
}

/** File › Print, Export PDF, Info. */
export function fileGroups() {
  return [group(t("group.print"), cmd("print", t("print.title"), () => openPrintView()), cmd("pdf", t("print.pdf"), () => exportPdf()), cmd("info", t("props.cmd"), () => openProperties()))];
}

function onKey(e) {
  if (document.querySelector(".overlay, .print-view")) return;
  if (e.ctrlKey && !e.shiftKey && !e.altKey && e.code === "KeyP") {
    e.preventDefault();
    e.stopPropagation();
    openPrintView();
  }
}

export function initPrint(statusFn) {
  setStatus = statusFn;
  document.addEventListener("keydown", onKey, true);
}
