// Anacleth Table: charts (stage 6f, GRD-CHT-001/005/006/007/018/023). Charts are drawn here
// as SVG in Anacleth's own style from the data the core sends (series values, categories,
// options); they float over the grid, anchored to cells. Insert › Charts, the Chart Design
// tab, moving, resizing, duplicating and deleting.
import { backend } from "./bridge.js";
import { ask } from "./dialog.js";
import { markEdited } from "./files.js";
import { closePop, popover } from "./format.js";
import { pickButton } from "./formulas.js";
import { language, t } from "./i18n.js";
import { logger } from "./log.js";
import { fitRibbon } from "./ribbonfit.js";
import { el, sheetDialog } from "./sheetdlg.js";
import { applyUpdate, cellAtPoint, commitPending, getRange, getZoom, isEditing, onDims, onUpdate, onZoom, rangeBox } from "./table.js";

const log = logger("charts");
let setStatus = () => {};
const wrap = () => document.querySelector(".grid-wrap");
const focusGrid = () => wrap()?.focus();

let charts = []; // ChartViews of the active sheet
let layer = null; // the element holding the chart frames
let selected = null; // id of the selected chart
let designTab = null;
let copied = null; // id of the chart copied with Ctrl+C

export const PALETTES = {
  anacleth: ["5B8FD9", "F0A35E", "6FBF73", "A57FD8", "E26D6D", "4FB6B0", "E8C35A", "8E8E93"],
  blue: ["1F4E79", "2E75B6", "5B9BD5", "9DC3E6", "BDD7EE", "DEEBF7", "0B3A5F", "7FA9D3"],
  green: ["375623", "548235", "70AD47", "A9D18E", "C5E0B4", "E2F0D9", "2A4019", "8CBF6E"],
  orange: ["843C0C", "C55A11", "ED7D31", "F4B183", "F8CBAD", "FBE5D6", "5E2A08", "F0A35E"],
  gray: ["262626", "404040", "595959", "7F7F7F", "A6A6A6", "BFBFBF", "D9D9D9", "0D0D0D"],
};

const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

/* ---------- drawing ---------- */

/** Round tick steps (1, 2, 5 × 10^n) covering [lo, hi]. */
function niceScale(lo, hi, count = 5) {
  if (lo === hi) {
    hi = lo === 0 ? 1 : lo + Math.abs(lo);
    lo = Math.min(0, lo);
  }
  const raw = (hi - lo) / count;
  const mag = 10 ** Math.floor(Math.log10(raw));
  const step = [1, 2, 2.5, 5, 10].map((m) => m * mag).find((s) => s >= raw) ?? 10 * mag;
  const min = Math.floor(lo / step) * step;
  const max = Math.ceil(hi / step) * step;
  const ticks = [];
  for (let v = min; v <= max + step / 2; v += step) ticks.push(Math.round(v / step) * step);
  return { min, max, ticks, step };
}

function numberText(v, percent = false) {
  const loc = language() === "it" ? "it-IT" : "en-US";
  if (percent) return `${Math.round(v * 100) / 100}%`.replace(".", loc === "it-IT" ? "," : ".");
  const abs = Math.abs(v);
  const digits = abs >= 100 || Number.isInteger(v) ? 0 : abs >= 1 ? 1 : 2;
  return v.toLocaleString(loc, { maximumFractionDigits: digits });
}

/** Text width estimate (the SVG is drawn without measuring). */
const textW = (s, size) => String(s).length * size * 0.56;

function titleOf(c) {
  if (c.title == null) return null;
  if (c.title !== "") return c.title;
  // Automatic title: the series name when there is one series, none otherwise (as files show it)
  if (["pie", "doughnut"].includes(c.kind) || c.names.length === 1) return c.names[0] ?? null;
  return null;
}

/** The chart as SVG, `w` × `h` logical pixels. */
export function renderChart(c, w, h) {
  const colors = PALETTES[c.colors] ?? PALETTES.anacleth;
  const col = (i) => `#${colors[i % colors.length]}`;
  const pie = c.kind === "pie" || c.kind === "doughnut";
  const out = [];
  const FS = 11;
  let top = 10;
  let bottom = h - 10;
  let left = 12;
  let right = w - 12;
  const title = titleOf(c);
  if (title) {
    out.push(`<text x="${w / 2}" y="${top + 14}" text-anchor="middle" class="ch-title">${esc(title)}</text>`);
    top += 26;
  }
  if (!["column", "bar", "line", "pie", "doughnut"].includes(c.kind)) {
    out.push(`<rect x="${left}" y="${top}" width="${right - left}" height="${bottom - top}" rx="6" fill="#f2f2f4"/>`);
    out.push(`<text x="${w / 2}" y="${(top + bottom) / 2}" text-anchor="middle" class="ch-note">${esc(t("chart.unsupported", { kind: c.kind }))}</text>`);
    return out.join("");
  }
  // Legend
  const entries = pie ? c.categories.map((cat, i) => [cat, col(i)]) : c.names.map((n, i) => [n, c.kind === "line" ? col(i) : col(i)]);
  if (c.legend && entries.length) {
    const pos = c.legend;
    if (pos === "b" || pos === "t") {
      const widths = entries.map(([n]) => 16 + textW(n, FS) + 12);
      const total = widths.reduce((a, b) => a + b, 0);
      let x = Math.max(left, (w - total) / 2);
      const y = pos === "b" ? bottom - 6 : top + 8;
      entries.forEach(([n, color], i) => {
        out.push(`<rect x="${x}" y="${y - 8}" width="10" height="10" rx="2" fill="${color}"/><text x="${x + 14}" y="${y + 1}" class="ch-label">${esc(n)}</text>`);
        x += widths[i];
      });
      if (pos === "b") bottom -= 22;
      else top += 22;
    } else {
      const lw = Math.min(w * 0.35, Math.max(...entries.map(([n]) => textW(n, FS))) + 30);
      const x = pos === "r" ? right - lw + 8 : left;
      let y = Math.max(top + 6, (top + bottom) / 2 - (entries.length * 18) / 2);
      for (const [n, color] of entries) {
        out.push(`<rect x="${x}" y="${y}" width="10" height="10" rx="2" fill="${color}"/><text x="${x + 14}" y="${y + 9}" class="ch-label">${esc(n)}</text>`);
        y += 18;
      }
      if (pos === "r") right -= lw;
      else left += lw;
    }
  }
  if (pie) {
    drawPie(c, out, { left, top, right, bottom }, col);
    return out.join("");
  }
  drawCartesian(c, out, { left, top, right, bottom }, col, FS);
  return out.join("");
}

function drawPie(c, out, box, col) {
  const cx = (box.left + box.right) / 2;
  const cy = (box.top + box.bottom) / 2;
  const R = Math.max(10, Math.min(box.right - box.left, box.bottom - box.top) / 2 - 6);
  const rings = c.kind === "doughnut" ? c.values : c.values.slice(0, 1);
  const hole = c.kind === "doughnut" ? 0.5 : 0;
  const band = (R * (1 - hole)) / Math.max(1, rings.length);
  rings.forEach((vals, k) => {
    const nums = vals.map((v) => Math.abs(v ?? 0));
    const total = nums.reduce((a, b) => a + b, 0) || 1;
    const r1 = R - k * band;
    const r0 = Math.max(0, r1 - band);
    let a = -Math.PI / 2;
    nums.forEach((v, i) => {
      if (!v) return;
      const da = (v / total) * Math.PI * 2;
      const a2 = a + da;
      const large = da > Math.PI ? 1 : 0;
      const p = (r, ang) => `${cx + r * Math.cos(ang)},${cy + r * Math.sin(ang)}`;
      const path =
        da >= Math.PI * 2 - 1e-6
          ? `M${p(r1, a)}A${r1},${r1} 0 1 1 ${p(r1, a + Math.PI)}A${r1},${r1} 0 1 1 ${p(r1, a)}` + (r0 ? `M${p(r0, a)}A${r0},${r0} 0 1 0 ${p(r0, a + Math.PI)}A${r0},${r0} 0 1 0 ${p(r0, a)}` : "")
          : r0
            ? `M${p(r1, a)}A${r1},${r1} 0 ${large} 1 ${p(r1, a2)}L${p(r0, a2)}A${r0},${r0} 0 ${large} 0 ${p(r0, a)}Z`
            : `M${cx},${cy}L${p(r1, a)}A${r1},${r1} 0 ${large} 1 ${p(r1, a2)}Z`;
      out.push(`<path d="${path}" fill="${col(i)}" stroke="#fff" stroke-width="1.5" fill-rule="evenodd"/>`);
      if (c.labels) {
        const mid = a + da / 2;
        const lr = r0 ? (r0 + r1) / 2 : r1 * 0.65;
        out.push(`<text x="${cx + lr * Math.cos(mid)}" y="${cy + lr * Math.sin(mid) + 4}" text-anchor="middle" class="ch-value-in">${esc(numberText(vals[i]))}</text>`);
      }
      a = a2;
    });
  });
}

function drawCartesian(c, out, box, col, FS) {
  const horizontal = c.kind === "bar";
  const n = Math.max(c.categories.length, ...c.values.map((v) => v.length), 1);
  const stacked = c.grouping === "stacked" || c.grouping === "percentStacked";
  const percent = c.grouping === "percentStacked";
  // Values as drawn (stacking and percentages)
  const totals = Array.from({ length: n }, (_, i) => c.values.reduce((a, v) => a + Math.abs(v[i] ?? 0), 0));
  const val = (s, i) => {
    const v = c.values[s][i];
    if (v == null) return null;
    return percent ? (totals[i] ? (v / totals[i]) * 100 : 0) : v;
  };
  const stackBase = (s, i) => {
    let pos = 0;
    let neg = 0;
    for (let k = 0; k < s; k++) {
      const v = val(k, i) ?? 0;
      if (v >= 0) pos += v;
      else neg += v;
    }
    return (val(s, i) ?? 0) >= 0 ? pos : neg;
  };
  let lo = 0;
  let hi = 0;
  for (let i = 0; i < n; i++) {
    if (stacked) {
      let pos = 0;
      let neg = 0;
      c.values.forEach((_, s) => {
        const v = val(s, i) ?? 0;
        if (v >= 0) pos += v;
        else neg += v;
      });
      hi = Math.max(hi, pos);
      lo = Math.min(lo, neg);
    } else {
      c.values.forEach((_, s) => {
        const v = val(s, i);
        if (v != null) {
          hi = Math.max(hi, v);
          lo = Math.min(lo, v);
        }
      });
    }
  }
  if (percent) {
    hi = Math.min(100, hi);
    lo = Math.max(-100, lo);
  }
  const scale = niceScale(lo, hi);
  // Room for labels and axis titles
  const tickTexts = scale.ticks.map((v) => numberText(v, percent));
  const tiny = Boolean(c.tiny);
  const valLabelW = tiny ? 0 : Math.max(...tickTexts.map((s) => textW(s, FS))) + 8;
  const catLabelW = tiny ? 0 : Math.min(120, Math.max(0, ...c.categories.map((s) => textW(s, FS))) + 8);
  let { left, top, right, bottom } = box;
  if (c.yTitle) {
    if (horizontal) bottom -= 18;
    else left += 18;
  }
  if (c.xTitle) {
    if (horizontal) left += 18;
    else bottom -= 18;
  }
  if (!tiny) {
    if (horizontal) left += catLabelW;
    else left += valLabelW;
    bottom -= 18;
    right -= 6;
    top += 4;
  }
  const W = right - left;
  const H = bottom - top;
  if (W <= 10 || H <= 10) return;
  const pos = (v) => (horizontal ? left + ((v - scale.min) / (scale.max - scale.min)) * W : bottom - ((v - scale.min) / (scale.max - scale.min)) * H);
  // Grid and value labels
  for (let k = 0; k < scale.ticks.length; k++) {
    const v = scale.ticks[k];
    const p = pos(v);
    if (horizontal) {
      if (c.gridlines) out.push(`<line x1="${p}" y1="${top}" x2="${p}" y2="${bottom}" class="ch-grid"/>`);
      out.push(`<text x="${p}" y="${bottom + 14}" text-anchor="middle" class="ch-label">${esc(tickTexts[k])}</text>`);
    } else {
      if (c.gridlines) out.push(`<line x1="${left}" y1="${p}" x2="${right}" y2="${p}" class="ch-grid"/>`);
      out.push(`<text x="${left - 6}" y="${p + 4}" text-anchor="end" class="ch-label">${esc(tickTexts[k])}</text>`);
    }
  }
  // Axis line at zero and category labels
  const zero = pos(Math.max(scale.min, Math.min(scale.max, 0)));
  const bandSize = (horizontal ? H : W) / n;
  const every = Math.max(1, Math.ceil((n * (horizontal ? 14 : 48)) / (horizontal ? H : W)));
  for (let i = 0; i < n; i++) {
    if (i % every) continue;
    const label = c.categories[i] ?? String(i + 1);
    if (horizontal) {
      const y = top + bandSize * (i + 0.5);
      out.push(`<text x="${left - 6}" y="${y + 4}" text-anchor="end" class="ch-label">${esc(label.length > 18 ? `${label.slice(0, 17)}…` : label)}</text>`);
    } else {
      const x = left + bandSize * (i + 0.5);
      const maxChars = Math.max(3, Math.floor((bandSize * every) / (FS * 0.56)));
      out.push(`<text x="${x}" y="${bottom + 14}" text-anchor="middle" class="ch-label">${esc(label.length > maxChars ? `${label.slice(0, maxChars - 1)}…` : label)}</text>`);
    }
  }
  if (horizontal) out.push(`<line x1="${zero}" y1="${top}" x2="${zero}" y2="${bottom}" class="ch-axis"/>`);
  else out.push(`<line x1="${left}" y1="${zero}" x2="${right}" y2="${zero}" class="ch-axis"/>`);
  // Axis titles
  if (c.xTitle) {
    if (horizontal) out.push(`<text transform="translate(${box.left + 10},${(top + bottom) / 2}) rotate(-90)" text-anchor="middle" class="ch-axis-title">${esc(c.xTitle)}</text>`);
    else out.push(`<text x="${(left + right) / 2}" y="${box.bottom - 4}" text-anchor="middle" class="ch-axis-title">${esc(c.xTitle)}</text>`);
  }
  if (c.yTitle) {
    if (horizontal) out.push(`<text x="${(left + right) / 2}" y="${box.bottom - 4}" text-anchor="middle" class="ch-axis-title">${esc(c.yTitle)}</text>`);
    else out.push(`<text transform="translate(${box.left + 10},${(top + bottom) / 2}) rotate(-90)" text-anchor="middle" class="ch-axis-title">${esc(c.yTitle)}</text>`);
  }
  const S = c.values.length;
  if (c.kind === "line") {
    for (let s = 0; s < S; s++) {
      let d = "";
      let pen = false;
      const pts = [];
      for (let i = 0; i < n; i++) {
        const v = val(s, i);
        if (v == null) {
          pen = false;
          continue;
        }
        const y = pos(stacked ? stackBase(s, i) + v : v);
        const x = left + bandSize * (i + 0.5);
        d += `${pen ? "L" : "M"}${x},${y}`;
        pen = true;
        pts.push([x, y, c.values[s][i]]);
      }
      out.push(`<path d="${d}" fill="none" stroke="${col(s)}" stroke-width="2.25" stroke-linejoin="round" stroke-linecap="round"/>`);
      for (const [x, y, v] of pts) {
        if (c.markers) out.push(`<circle cx="${x}" cy="${y}" r="3.2" fill="#fff" stroke="${col(s)}" stroke-width="1.8"/>`);
        if (c.labels) out.push(`<text x="${x}" y="${y - 7}" text-anchor="middle" class="ch-value">${esc(numberText(v))}</text>`);
      }
    }
    return;
  }
  // Columns and bars: clustered side by side, stacked on each other
  const slots = stacked ? 1 : S;
  const thick = bandSize / (slots + 1.5);
  for (let s = 0; s < S; s++) {
    for (let i = 0; i < n; i++) {
      const v = val(s, i);
      if (v == null) continue;
      const base = stacked ? stackBase(s, i) : 0;
      const a = pos(base);
      const b = pos(base + v);
      const start = bandSize * i + thick * 0.75 + (stacked ? 0 : s * thick);
      if (horizontal) {
        const y = top + start;
        out.push(`<rect x="${Math.min(a, b)}" y="${y}" width="${Math.max(0.5, Math.abs(b - a))}" height="${thick}" fill="${col(s)}" rx="1.5"/>`);
        if (c.labels) out.push(`<text x="${Math.max(a, b) + 4}" y="${y + thick / 2 + 4}" class="ch-value">${esc(numberText(c.values[s][i]))}</text>`);
      } else {
        const x = left + start;
        out.push(`<rect x="${x}" y="${Math.min(a, b)}" width="${thick}" height="${Math.max(0.5, Math.abs(b - a))}" fill="${col(s)}" rx="1.5"/>`);
        if (c.labels) out.push(`<text x="${x + thick / 2}" y="${(stacked ? (a + b) / 2 + 4 : Math.min(a, b) - 4)}" text-anchor="middle" class="${stacked ? "ch-value-in" : "ch-value"}">${esc(numberText(c.values[s][i]))}</text>`);
      }
    }
  }
}

/* ---------- placing frames over the grid ---------- */

function frameBox(a) {
  const z = getZoom();
  const p1 = rangeBox(a.r1, a.c1, a.r1, a.c1);
  const p2 = rangeBox(a.r2, a.c2, a.r2, a.c2);
  const x1 = p1.left + a.dx1 * z;
  const y1 = p1.top + a.dy1 * z;
  const x2 = p2.left + a.dx2 * z;
  const y2 = p2.top + a.dy2 * z;
  return { x: x1, y: y1, w: Math.max(40, x2 - x1), h: Math.max(30, y2 - y1) };
}

/** The cell (and offset in logical pixels) under a point of the scrolling grid. */
function cellAt(x, y) {
  const p = cellAtPoint(x, y);
  return { r: p.r, c: p.c, d: { x: p.dx, y: p.dy } };
}

function anchorFrom(x1, y1, x2, y2) {
  const a = cellAt(x1, y1);
  const b = cellAt(x2, y2);
  return { c1: a.c, dx1: a.d.x, r1: a.r, dy1: a.d.y, c2: b.c, dx2: b.d.x, r2: b.r, dy2: b.d.y };
}

function draw() {
  if (!layer) return;
  const z = getZoom();
  const keep = new Set();
  for (const c of charts) {
    keep.add(String(c.id));
    let f = layer.querySelector(`[data-id="${c.id}"]`);
    if (!f) {
      f = el("div", { className: "chart-frame" });
      f.dataset.id = c.id;
      f.addEventListener("mousedown", (e) => startDrag(e, c.id, null));
      f.addEventListener("dblclick", () => openDesign());
      f.addEventListener("contextmenu", (e) => chartMenu(e, c.id));
      for (const h of ["nw", "n", "ne", "e", "se", "s", "sw", "w"]) {
        const hd = el("span", { className: `chart-handle ${h}` });
        hd.addEventListener("mousedown", (e) => startDrag(e, c.id, h));
        f.append(hd);
      }
      f.prepend(el("div", { className: "chart-svg" }));
      layer.append(f);
    }
    const box = frameBox(c.anchor);
    if (!box) {
      f.style.display = "none";
      continue;
    }
    f.style.display = "";
    Object.assign(f.style, { left: `${box.x}px`, top: `${box.y}px`, width: `${box.w}px`, height: `${box.h}px` });
    f.classList.toggle("selected", selected === c.id);
    const lw = box.w / z;
    const lh = box.h / z;
    const key = JSON.stringify([c, Math.round(lw), Math.round(lh)]);
    if (f.dataset.key !== key) {
      f.dataset.key = key;
      f.querySelector(".chart-svg").innerHTML = `<svg viewBox="0 0 ${lw} ${lh}" width="100%" height="100%" preserveAspectRatio="none">${renderChart(c, lw, lh)}</svg>`;
    }
  }
  for (const f of [...layer.children]) if (!keep.has(f.dataset.id)) f.remove();
}

/* ---------- selection, move, resize ---------- */

function select(id) {
  selected = id;
  draw();
  syncTab();
}

function startDrag(e, id, handle) {
  if (e.button !== 0) return;
  e.preventDefault();
  e.stopPropagation();
  commitPending();
  select(id);
  wrap().focus({ preventScroll: true });
  const f = layer.querySelector(`[data-id="${id}"]`);
  const start = { x: e.clientX, y: e.clientY, left: f.offsetLeft, top: f.offsetTop, w: f.offsetWidth, h: f.offsetHeight };
  let moved = false;
  const move = (ev) => {
    const dx = ev.clientX - start.x;
    const dy = ev.clientY - start.y;
    if (Math.abs(dx) + Math.abs(dy) > 2) moved = true;
    let { left, top, w, h } = start;
    if (!handle) {
      left += dx;
      top += dy;
    } else {
      if (handle.includes("e")) w += dx;
      if (handle.includes("s")) h += dy;
      if (handle.includes("w")) {
        left += dx;
        w -= dx;
      }
      if (handle.includes("n")) {
        top += dy;
        h -= dy;
      }
      if (ev.shiftKey && handle.length === 2) {
        const ratio = start.w / start.h;
        if (w / h > ratio) w = h * ratio;
        else h = w / ratio;
      }
      w = Math.max(60, w);
      h = Math.max(40, h);
    }
    Object.assign(f.style, { left: `${Math.max(0, left)}px`, top: `${Math.max(0, top)}px`, width: `${w}px`, height: `${h}px` });
  };
  const up = async () => {
    window.removeEventListener("mousemove", move);
    window.removeEventListener("mouseup", up);
    if (!moved) return;
    const x1 = f.offsetLeft;
    const y1 = f.offsetTop;
    const anchor = anchorFrom(x1, y1, x1 + f.offsetWidth, y1 + f.offsetHeight);
    try {
      applyUpdate(await backend.tableChartSet(id, { anchor }));
      markEdited();
    } catch (err) {
      setStatus(String(err), true);
      draw();
    }
  };
  window.addEventListener("mousemove", move);
  window.addEventListener("mouseup", up);
}

async function chartAction(id, action) {
  try {
    const r = await backend.tableChartAction(id, action);
    applyUpdate(r.update);
    markEdited();
    select(action === "duplicate" ? r.id : null);
    setStatus(t(`chart.${action}d`));
  } catch (e) {
    setStatus(String(e), true);
  }
  focusGrid();
}

function chartMenu(e, id) {
  e.preventDefault();
  e.stopPropagation();
  select(id);
  popover({ x: e.clientX, y: e.clientY }, (pop) => {
    pop.classList.add("border-pop", "context-menu");
    const item = (label, fn, key = "") => {
      const x = el("button", { className: "menu-item" });
      x.innerHTML = `<span></span>${key ? `<kbd>${key}</kbd>` : ""}`;
      x.firstChild.textContent = label;
      x.addEventListener("click", () => {
        closePop();
        fn();
      });
      pop.append(x);
    };
    item(t("chart.design"), openDesign);
    item(t("chart.data"), () => changeData(id));
    item(t("chart.duplicate"), () => chartAction(id, "duplicate"), "Ctrl+D");
    item(t("chart.delete"), () => chartAction(id, "delete"), t("key.delete"));
  });
}

/* ---------- insert (GRD-CHT-001) ---------- */

const KINDS = {
  column: [["clustered", false], ["stacked", false], ["percentStacked", false]],
  bar: [["clustered", false], ["stacked", false], ["percentStacked", false]],
  line: [["standard", false], ["standard", true], ["stacked", false], ["percentStacked", false]],
  pie: [["pie", false], ["doughnut", false]],
};

/** A small picture of a chart kind for menus. */
function kindIcon(kind, grouping, markers = false) {
  const sample = { kind, grouping, markers, colors: "anacleth", legend: null, title: null, labels: false, gridlines: false, names: ["a", "b"], categories: ["", "", ""], values: kind === "pie" || kind === "doughnut" ? [[3, 2, 1.4]] : [[3, 5, 4], [2, 3, 5]] };
  return `<svg viewBox="0 0 56 40" width="42" height="30" class="chart-icon">${renderChartTiny(sample)}</svg>`;
}

function renderChartTiny(c) {
  // The real drawing at a small size, without labels or margins
  const out = [];
  const colors = PALETTES.anacleth;
  const col = (i) => `#${colors[i % colors.length]}`;
  const box = { left: 4, top: 4, right: 52, bottom: 36 };
  if (c.kind === "pie" || c.kind === "doughnut") drawPie(c, out, box, col);
  else drawCartesian({ ...c, tiny: true }, out, box, col, 11);
  return out.join("").replace(/<text[^>]*>.*?<\/text>/g, "");
}

export async function insertChart(kind, grouping, markers = false) {
  if (!(await commitPending())) return;
  const g = getRange();
  const realKind = kind === "pie" && grouping === "doughnut" ? "doughnut" : kind;
  const group = kind === "pie" ? "clustered" : grouping;
  try {
    const r = await backend.tableChartInsert(g, realKind, group, markers);
    applyUpdate(r.update);
    markEdited();
    select(r.id);
    setStatus(t("chart.inserted"));
    log.info(`chart inserted: ${realKind} ${group}`);
  } catch (e) {
    setStatus(String(e), true);
  }
  focusGrid();
}

function kindMenu(anchor, kind, pick) {
  popover(anchor, (pop) => {
    pop.classList.add("chart-kinds");
    for (const [grouping, markers] of KINDS[kind]) {
      const real = kind === "pie" ? grouping : kind;
      const b = el("button", { className: "chart-kind", type: "button" });
      b.innerHTML = `${kindIcon(real, kind === "pie" ? "clustered" : grouping, markers)}<span></span>`;
      b.querySelector("span").textContent = t(`chart.kind.${kind}.${grouping}${markers ? ".markers" : ""}`);
      b.addEventListener("click", () => {
        closePop();
        pick(kind, grouping, markers);
      });
      pop.append(b);
    }
  });
}

const ICONS = {
  column: '<path d="M5 20V11M10 20V6M15 20v-8M20 20V9" stroke-width="3"/>',
  bar: '<path d="M4 6h10M4 10h15M4 14h8M4 18h12" stroke-width="3"/>',
  line: '<path d="M4 17l5-6 4 3 7-8"/><path d="M4 20h16" stroke-width="1"/>',
  pie: '<path d="M12 4a8 8 0 1 0 8 8h-8z"/><path d="M14 2.5a8 8 0 0 1 7.5 7.5H14z"/>',
  design: '<rect x="3.5" y="4" width="17" height="16" rx="1.5"/><path d="M7 16v-4M11 16V8M15 16v-6"/>',
  switch: '<path d="M7 4v16M4 7l3-3 3 3M17 20V4M14 17l3 3 3-3"/>',
  data: '<rect x="3.5" y="4" width="17" height="16" rx="1.5"/><path d="M3.5 9h17M9 4v16"/>',
  title: '<path d="M5 6h14M12 6v13"/>',
  legend: '<rect x="4" y="6" width="4" height="4"/><path d="M11 8h9"/><rect x="4" y="14" width="4" height="4"/><path d="M11 16h9"/>',
  labels: '<path d="M6 20V12M12 20V8M18 20v-6"/><path d="M5 9h2M11 5h2M17 11h2"/>',
  grid: '<path d="M4 6h16M4 10h16M4 14h16M4 18h16"/>',
  axes: '<path d="M5 4v15h15"/><path d="M8 8h4"/>',
  markers: '<path d="M4 16l6-6 4 3 6-6"/><circle cx="10" cy="10" r="1.8"/><circle cx="14" cy="13" r="1.8"/>',
  colors: '<circle cx="9" cy="9" r="4"/><circle cx="15" cy="9" r="4"/><circle cx="12" cy="15" r="4"/>',
  duplicate: '<rect x="8" y="8" width="11" height="11" rx="1.5"/><path d="M5 15V6a1 1 0 0 1 1-1h9"/>',
  delete: '<path d="M5 7h14M10 7V5h4v2M7 7l1 12h8l1-12"/>',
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

/** Insert › Charts. */
export function insertChartsGroup() {
  const pick = (kind, grouping, markers) => insertChart(kind, grouping, markers);
  return group(
    t("chart.group.charts"),
    cmd("column", t("chart.cmd.column"), (b) => kindMenu(b, "column", pick)),
    cmd("bar", t("chart.cmd.bar"), (b) => kindMenu(b, "bar", pick)),
    cmd("line", t("chart.cmd.line"), (b) => kindMenu(b, "line", pick)),
    cmd("pie", t("chart.cmd.pie"), (b) => kindMenu(b, "pie", pick)),
  );
}

/* ---------- Chart Design (GRD-CHT-018) ---------- */

const current = () => charts.find((c) => c.id === selected) ?? null;

async function patch(p) {
  const c = current();
  if (!c) return;
  try {
    applyUpdate(await backend.tableChartSet(c.id, p));
    markEdited();
  } catch (e) {
    setStatus(t(`chart.err.${e}`) === `chart.err.${e}` ? String(e) : t(`chart.err.${e}`), true);
  }
}

async function textDialog(title, label, value) {
  const r = await ask({ title, input: { label, value }, buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  return r.button === "ok" ? r.value ?? "" : null;
}

async function changeData(id) {
  const c = charts.find((x) => x.id === id);
  if (!c) return;
  let handle = null;
  const input = el("input", { type: "text", value: c.source ? `=${c.source}` : "", spellcheck: false });
  const err = el("p", { className: "error small" });
  const body = el("div", { className: "nm-body" }, el("label", { textContent: t("chart.data.label") }), el("span", { className: "fa-field" }, input, pickButton(input, () => handle, { absolute: true, sheet: true, prefix: "=" })), err);
  await sheetDialog({
    title: t("chart.data"),
    body,
    cls: "nm-dialog",
    onOpen: (h) => (handle = h),
    buttons: [
      { id: "cancel", label: t("btn.cancel") },
      {
        id: "ok",
        label: t("btn.ok"),
        primary: true,
        keep: true,
        onClick: (h) => {
          backend
            .tableChartSource(id, input.value)
            .then((u) => {
              applyUpdate(u);
              markEdited();
              h.done("ok");
            })
            .catch(() => (err.textContent = t("chart.err.REF")));
        },
      },
    ],
  });
  focusGrid();
}

function menuOf(anchor, items) {
  popover(anchor, (pop) => {
    pop.classList.add("border-pop");
    for (const [label, on, fn] of items) {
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

function designGroups(c) {
  const pie = c.kind === "pie" || c.kind === "doughnut";
  const typeBtn = cmd("design", t("chart.changetype"), (b) =>
    popover(b, (pop) => {
      pop.classList.add("chart-kinds", "wide");
      for (const kind of Object.keys(KINDS)) {
        for (const [grouping, markers] of KINDS[kind]) {
          const real = kind === "pie" ? grouping : kind;
          const g = kind === "pie" ? "clustered" : grouping;
          const x = el("button", { className: "chart-kind", type: "button", title: t(`chart.kind.${kind}.${grouping}${markers ? ".markers" : ""}`) });
          x.innerHTML = kindIcon(real, g, markers);
          x.setAttribute("aria-pressed", String(c.kind === real && (pie || c.grouping === g) && (kind !== "line" || c.markers === markers)));
          x.addEventListener("click", () => {
            closePop();
            patch({ kind: real, grouping: g, markers });
          });
          pop.append(x);
        }
      }
    }),
  );
  const titleBtn = cmd("title", t("chart.el.title"), (b) =>
    menuOf(b, [
      [t("chart.none"), c.title == null, () => patch({ title: null })],
      [t("chart.auto"), c.title === "", () => patch({ title: "" })],
      [t("chart.custom"), c.title != null && c.title !== "", async () => {
        const v = await textDialog(t("chart.el.title"), t("chart.title.label"), titleOf(c) ?? "");
        if (v != null) patch({ title: v.trim() ? v : "" });
      }],
    ]),
    true,
  );
  const legendBtn = cmd("legend", t("chart.el.legend"), (b) =>
    menuOf(b, [
      [t("chart.none"), c.legend == null, () => patch({ legend: null })],
      [t("chart.pos.r"), c.legend === "r", () => patch({ legend: "r" })],
      [t("chart.pos.b"), c.legend === "b", () => patch({ legend: "b" })],
      [t("chart.pos.t"), c.legend === "t", () => patch({ legend: "t" })],
      [t("chart.pos.l"), c.legend === "l", () => patch({ legend: "l" })],
    ]),
    true,
  );
  const labelsBtn = cmd("labels", t("chart.el.labels"), () => patch({ labels: !c.labels }), true);
  labelsBtn.setAttribute("aria-pressed", String(c.labels));
  const els = [titleBtn, legendBtn, labelsBtn];
  if (!pie) {
    const gridBtn = cmd("grid", t("chart.el.grid"), () => patch({ gridlines: !c.gridlines }), true);
    gridBtn.setAttribute("aria-pressed", String(c.gridlines));
    const axesBtn = cmd("axes", t("chart.el.axes"), async () => {
      const x = await textDialog(t("chart.el.axes"), t(c.kind === "bar" ? "chart.axis.y" : "chart.axis.x"), c.xTitle ?? "");
      if (x == null) return;
      const y = await textDialog(t("chart.el.axes"), t(c.kind === "bar" ? "chart.axis.x" : "chart.axis.y"), c.yTitle ?? "");
      if (y == null) return;
      patch({ xTitle: x.trim() || null, yTitle: y.trim() || null });
    }, true);
    els.push(gridBtn, axesBtn);
    if (c.kind === "line") {
      const mk = cmd("markers", t("chart.el.markers"), () => patch({ markers: !c.markers }), true);
      mk.setAttribute("aria-pressed", String(c.markers));
      els.push(mk);
    }
  }
  const stacks = [];
  for (let i = 0; i < els.length; i += 3) stacks.push(el("div", { className: "stack" }, ...els.slice(i, i + 3)));
  const colorsBtn = cmd("colors", t("chart.colors"), (b) =>
    popover(b, (pop) => {
      pop.classList.add("border-pop");
      for (const [name, list] of Object.entries(PALETTES)) {
        const x = el("button", { className: "menu-item chart-palette" });
        x.innerHTML = `<span></span><span class="sw">${list.slice(0, 6).map((h) => `<i style="background:#${h}"></i>`).join("")}</span>`;
        x.firstChild.textContent = t(`chart.palette.${name}`);
        x.addEventListener("click", () => {
          closePop();
          patch({ colors: name });
        });
        pop.append(x);
      }
    }),
  );
  return [
    group(t("chart.group.type"), typeBtn),
    group(t("chart.group.data"), el("div", { className: "stack" }, cmd("switch", t("chart.switch"), () => patch({ switchRows: true }), true), cmd("data", t("chart.data"), () => changeData(c.id), true))),
    group(t("chart.group.elements"), ...stacks),
    group(t("chart.group.style"), colorsBtn),
    group(t("chart.group.arrange"), el("div", { className: "stack" }, cmd("duplicate", t("chart.duplicate"), () => chartAction(c.id, "duplicate"), true), cmd("delete", t("chart.delete"), () => chartAction(c.id, "delete"), true))),
  ];
}

function renderDesign() {
  if (designTab?.getAttribute("aria-selected") !== "true") return;
  const c = current();
  const groups = document.getElementById("groups");
  if (!c || !groups) return;
  groups.replaceChildren(...designGroups(c));
  fitRibbon();
}

function openDesign() {
  syncTab();
  designTab?.click();
}

function syncTab() {
  const tabs = document.getElementById("tabs");
  if (!tabs) return;
  const c = current();
  if (c && !designTab) {
    designTab = el("button", { className: "tab context-tab", textContent: t("chart.tab") });
    designTab.setAttribute("role", "tab");
    designTab.setAttribute("aria-selected", "false");
    designTab.addEventListener("click", () => {
      tabs.querySelectorAll(".tab").forEach((x) => x.setAttribute("aria-selected", "false"));
      designTab.setAttribute("aria-selected", "true");
      renderDesign();
    });
    tabs.append(designTab);
  } else if (!c && designTab) {
    const wasOpen = designTab.getAttribute("aria-selected") === "true";
    designTab.remove();
    designTab = null;
    if (wasOpen) tabs.querySelectorAll(".tab")[1]?.click();
  } else if (c) {
    renderDesign();
  }
}

/* ---------- keys ---------- */

function onKey(e) {
  if (document.querySelector(".overlay")) return;
  const focus = document.activeElement;
  if (isEditing() || focus?.closest?.("input, textarea, select")) return;
  if (e.altKey && !e.ctrlKey && e.key === "F1") {
    e.preventDefault();
    e.stopPropagation();
    insertChart("column", "clustered");
    return;
  }
  if (selected == null) return;
  let action = null;
  if (e.key === "Delete" || e.key === "Backspace") action = () => chartAction(selected, "delete");
  else if (e.key === "Escape") action = () => select(null);
  else if (e.ctrlKey && e.code === "KeyD") action = () => chartAction(selected, "duplicate");
  else if (e.ctrlKey && e.code === "KeyC") action = () => {
    copied = selected;
    setStatus(t("chart.copied"));
  };
  else if (e.ctrlKey && e.code === "KeyV" && copied != null) action = () => chartAction(copied, "duplicate");
  if (!action) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  action();
}

export function initCharts(statusFn) {
  setStatus = statusFn;
  layer = el("div", { className: "chart-layer" });
  wrap().append(layer);
  onUpdate((u) => {
    if (!("charts" in u)) return;
    charts = u.charts ?? [];
    if (selected != null && !current()) selected = null;
    draw();
    syncTab();
  });
  onDims(draw);
  onZoom(draw);
  // A click on the cells deselects the chart
  document.getElementById("grid")?.addEventListener("mousedown", () => {
    if (selected != null) select(null);
  });
  window.addEventListener("keydown", onKey, true);
}
