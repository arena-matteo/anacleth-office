// Anacleth Table: tables (stage 6e, GRD-TBL-001/002/005). Create Table (Insert › Table,
// Ctrl+T, Home › Format as Table with its style gallery) and the Table Design tab shown while
// a table cell is selected: name, resize, convert to range, style options and styles.
import { backend } from "./bridge.js";
import { ask } from "./dialog.js";
import { markEdited } from "./files.js";
import { closePop, popover } from "./format.js";
import { pickButton, rangeText } from "./formulas.js";
import { t } from "./i18n.js";
import { logger } from "./log.js";
import { fitRibbon } from "./ribbonfit.js";
import { el, sheetDialog } from "./sheetdlg.js";
import { applyUpdate, commitPending, getActive, getRange, isEditing, onSelectionChange, onUpdate, selectRange } from "./table.js";

const log = logger("tables");
let setStatus = () => {};
const wrap = () => document.querySelector(".grid-wrap");
const focusGrid = () => wrap()?.focus();

let tables = []; // TableViews of the active sheet
let designTab = null;
let tablesKey = "";
let shownId = null; // the table the Design tab shows

const tableAt = (r, c) => tables.find((x) => r >= x.range[0] && r <= x.range[2] && c >= x.range[1] && c <= x.range[3]) ?? null;

function message(code, prefix) {
  const msg = t(`${prefix}.${code}`);
  setStatus(msg === `${prefix}.${code}` ? String(code) : msg, true);
}

/** "A1:C9", "=$A$1:$C$9", "Foglio1!A1:C9" -> {r1, c1, r2, c2} or null. */
function parseRange(text) {
  const s = text.trim().replace(/^=/, "").replace(/^.*!/, "").replace(/\$/g, "");
  const m = /^([A-Za-z]{1,3})(\d+)(?::([A-Za-z]{1,3})(\d+))?$/.exec(s);
  if (!m) return null;
  const col = (l) => [...l.toUpperCase()].reduce((n, ch) => n * 26 + ch.charCodeAt(0) - 64, 0) - 1;
  const a = { r: Number(m[2]) - 1, c: col(m[1]) };
  const b = m[3] ? { r: Number(m[4]) - 1, c: col(m[3]) } : a;
  return { r1: Math.min(a.r, b.r), c1: Math.min(a.c, b.c), r2: Math.max(a.r, b.r), c2: Math.max(a.c, b.c) };
}

/* ---------- style previews (the same look the core paints, in small) ---------- */

const BASE = ["404040", "4472C4", "ED7D31", "A5A5A5", "FFC000", "5B9BD5", "70AD47"];
const mix = (hex, to, a) => {
  const v = parseInt(hex, 16);
  const ch = [(v >> 16) & 255, (v >> 8) & 255, v & 255].map((x) => Math.round(x + (to - x) * a));
  return ch.map((x) => x.toString(16).padStart(2, "0")).join("");
};
const tint = (h, a) => mix(h, 255, a);
const shade = (h, a) => mix(h, 0, a);

/** [header fill, header text, odd band fill, even band fill, line] of a style. */
function swatch(name) {
  const m = /^TableStyle(Light|Medium|Dark)(\d+)$/.exec(name) ?? [null, "Medium", "2"];
  const fam = m[1];
  const n = Math.max(1, Number(m[2]));
  const variant = Math.floor((n - 1) / 7);
  const c = BASE[(n - 1) % 7];
  if (fam === "Light") {
    if (variant === 0) return ["ffffff", "000000", tint(c, 0.8), "ffffff", c];
    if (variant === 1) return [c, "ffffff", tint(c, 0.85), "ffffff", tint(c, 0.4)];
    return ["ffffff", "000000", tint(c, 0.8), "ffffff", tint(c, 0.4)];
  }
  if (fam === "Medium") {
    if (variant === 0) return [c, "ffffff", tint(c, 0.8), tint(c, 0.95), tint(c, 0.6)];
    if (variant === 1) return [shade(c, 0.25), "ffffff", tint(c, 0.6), tint(c, 0.8), "ffffff"];
    if (variant === 2) return ["404040", "ffffff", "e7e6e6", "ffffff", c];
    return [c, "ffffff", tint(c, 0.6), tint(c, 0.8), "ffffff"];
  }
  if (variant === 0) return ["000000", "ffffff", shade(c, 0.5), shade(c, 0.25), shade(c, 0.5)];
  return [shade(c, 0.5), "ffffff", tint(c, 0.6), tint(c, 0.8), "ffffff"];
}

function preview(name) {
  const [hf, , b1, b2, line] = swatch(name);
  const rows = [hf, b1, b2, b1, b2];
  const cells = rows.map((fill, i) => `<span style="background:#${fill};border-bottom:1px solid #${i === 0 ? line : "ffffff00"}"></span>`).join("");
  return `<span class="tbl-prev">${cells}</span>`;
}

const STYLES = [
  ["light", Array.from({ length: 21 }, (_, i) => `TableStyleLight${i + 1}`)],
  ["medium", Array.from({ length: 28 }, (_, i) => `TableStyleMedium${i + 1}`)],
  ["dark", Array.from({ length: 11 }, (_, i) => `TableStyleDark${i + 1}`)],
];

/** The gallery of table styles under `anchor`; `pick(name)` gets the choice. */
function styleGallery(anchor, current, pick) {
  popover(anchor, (pop) => {
    pop.classList.add("tbl-gallery");
    for (const [fam, names] of STYLES) {
      pop.append(el("div", { className: "pal-label", textContent: t(`tbl.fam.${fam}`) }));
      const grid = el("div", { className: "tbl-grid" });
      for (const n of names) {
        const b = el("button", { className: "tbl-tile", type: "button", title: n.replace("TableStyle", "").replace(/(\D)(\d)/, "$1 $2") });
        b.innerHTML = preview(n);
        b.setAttribute("aria-pressed", String(n === current));
        b.addEventListener("click", () => {
          closePop();
          pick(n);
        });
        grid.append(b);
      }
      pop.append(grid);
    }
  });
}

/* ---------- create (GRD-TBL-001) ---------- */

export async function createTable(style = null) {
  if (!(await commitPending())) return;
  const a = getActive();
  if (tableAt(a.row, a.col)) return message("OVERLAP", "tbl.err");
  const guess = await backend.tableTableGuess(getRange()).catch(() => null);
  const g0 = guess ? { r1: guess.range[0], c1: guess.range[1], r2: guess.range[2], c2: guess.range[3] } : getRange();
  let handle = null;
  const where = el("input", { type: "text", value: `=${rangeText(g0, { absolute: true })}`, spellcheck: false });
  const header = el("input", { type: "checkbox", checked: guess?.header ?? true });
  const err = el("p", { className: "error small" });
  const body = el(
    "div",
    { className: "nm-body" },
    el("label", { textContent: t("tbl.where") }),
    el("span", { className: "fa-field" }, where, pickButton(where, () => handle, { absolute: true, prefix: "=" })),
    el("label", { className: "check" }, header, el("span", { textContent: t("tbl.hasheaders") })),
    err,
  );
  await sheetDialog({
    title: t("tbl.create.title"),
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
          const g = parseRange(where.value);
          if (!g) {
            err.textContent = t("tbl.err.REF");
            return;
          }
          backend
            .tableTableCreate(g, header.checked, style)
            .then((r) => {
              applyUpdate(r.update);
              selectRange(...r.range, false);
              markEdited();
              const made = tables.find((x) => x.range[0] === r.range[0] && x.range[1] === r.range[1]);
              setStatus(t("tbl.created", { name: made?.name ?? "" }));
              log.info(`table created ${made?.name}`);
              h.done("ok");
            })
            .catch((e) => {
              const code = String(e);
              const msg = t(`tbl.err.${code}`);
              err.textContent = msg === `tbl.err.${code}` ? code : msg;
            });
        },
      },
    ],
  });
  focusGrid();
}

/* ---------- Table Design (GRD-TBL-002/005) ---------- */

async function setTable(patch) {
  const a = getActive();
  const tb = tableAt(a.row, a.col);
  if (!tb) return;
  try {
    applyUpdate(await backend.tableTableSet(tb.id, patch));
    markEdited();
  } catch (e) {
    const code = String(e);
    message(code, code.startsWith("NAME_") ? "names.err" : "tbl.err");
    renderDesign();
  }
}

async function resizeTable(tb) {
  let handle = null;
  const where = el("input", { type: "text", value: `=${rangeText({ r1: tb.range[0], c1: tb.range[1], r2: tb.range[2], c2: tb.range[3] }, { absolute: true })}`, spellcheck: false });
  const err = el("p", { className: "error small" });
  const body = el("div", { className: "nm-body" }, el("label", { textContent: t("tbl.resize.text") }), el("span", { className: "fa-field" }, where, pickButton(where, () => handle, { absolute: true, prefix: "=" })), el("p", { className: "muted small", textContent: t("tbl.resize.hint") }), err);
  await sheetDialog({
    title: t("tbl.resize"),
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
            .tableTableResize(tb.id, where.value)
            .then((u) => {
              applyUpdate(u);
              markEdited();
              h.done("ok");
            })
            .catch((e) => {
              const code = String(e);
              const msg = t(`tbl.err.${code}`);
              err.textContent = msg === `tbl.err.${code}` ? code : msg;
            });
        },
      },
    ],
  });
  focusGrid();
}

async function convertTable(tb) {
  const r = await ask({ title: t("tbl.convert"), text: t("tbl.convert.ask", { name: tb.name }), buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("tbl.convert.yes"), primary: true }] });
  if (r.button !== "ok") return focusGrid();
  try {
    applyUpdate(await backend.tableTableConvert(tb.id));
    markEdited();
    setStatus(t("tbl.converted", { name: tb.name }));
  } catch (e) {
    setStatus(String(e), true);
  }
  focusGrid();
}

function group(label, ...kids) {
  const g = el("div", { className: "group" });
  g.append(el("div", { className: "cmds" }, ...kids), el("span", { className: "label", textContent: label }));
  return g;
}

const ICONS = {
  table: '<rect x="3.5" y="4" width="17" height="16" rx="1.5"/><path d="M3.5 9h17M3.5 14h17M9 4v16M15 4v16"/><path d="M3.5 4h17v5h-17z" fill="currentColor" opacity=".25" stroke="none"/>',
  resize: '<rect x="3.5" y="4" width="11" height="10" rx="1"/><path d="M14 18h6v-6M14 18l6-6"/>',
  convert: '<rect x="3.5" y="4" width="17" height="16" rx="1.5"/><path d="M3.5 9h17M9 4v16"/><path d="m14 13 3 3m0-3-3 3"/>',
  styles: '<rect x="3.5" y="4" width="17" height="16" rx="1.5"/><path d="M3.5 9h17"/><path d="M3.5 4h17v5h-17z" fill="currentColor" opacity=".4" stroke="none"/><path d="M3.5 14h17"/>',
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

/** The groups of the Table Design tab for the table of the active cell. */
function designGroups(tb) {
  const name = el("input", { type: "text", className: "tbl-name", value: tb.name, spellcheck: false });
  name.addEventListener("keydown", (e) => {
    e.stopPropagation();
    if (e.key === "Enter") name.blur();
    if (e.key === "Escape") {
      name.value = tb.name;
      name.blur();
    }
  });
  name.addEventListener("change", () => setTable({ name: name.value }));
  const props = el("div", { className: "tbl-props" }, el("span", { className: "tbl-label", textContent: t("tbl.name") }), name, cmd("resize", t("tbl.resize"), () => resizeTable(tb), true));
  const check = (key, label, on, disabled = false) => {
    const x = el("input", { type: "checkbox", checked: on, disabled });
    x.addEventListener("change", () => setTable({ [key]: x.checked }));
    return el("label", { className: "tbl-check" }, x, el("span", { textContent: label }));
  };
  const options = el(
    "div",
    { className: "tbl-options" },
    check("header", t("tbl.opt.header"), tb.header, true),
    check("firstCol", t("tbl.opt.firstcol"), tb.firstCol),
    check("filterButton", t("tbl.opt.filter"), tb.filterButton),
    check("rowStripes", t("tbl.opt.rowstripes"), tb.rowStripes),
    check("lastCol", t("tbl.opt.lastcol"), tb.lastCol),
    check("colStripes", t("tbl.opt.colstripes"), tb.colStripes),
  );
  const stylesBtn = cmd("styles", t("tbl.styles"), (b) => styleGallery(b, tb.style, (n) => setTable({ style: n })));
  return [
    group(t("tbl.group.props"), props),
    group(t("tbl.group.tools"), cmd("convert", t("tbl.convert"), () => convertTable(tb))),
    group(t("tbl.group.options"), options),
    group(t("tbl.group.styles"), stylesBtn),
  ];
}

function renderDesign() {
  if (designTab?.getAttribute("aria-selected") !== "true") return;
  const a = getActive();
  const tb = tableAt(a.row, a.col);
  const groups = document.getElementById("groups");
  if (!tb || !groups) return;
  shownId = tb.id;
  groups.replaceChildren(...designGroups(tb));
  fitRibbon();
}

/** Shows the Table Design tab while a table cell is selected (redrawn only when the table
 *  under the cursor, or the tables, change). */
function syncTab(force = false) {
  const a = getActive();
  const tb = tableAt(a.row, a.col);
  const tabs = document.getElementById("tabs");
  if (!tabs) return;
  if (tb && !designTab) {
    designTab = el("button", { className: "tab context-tab", textContent: t("tbl.tab") });
    designTab.setAttribute("role", "tab");
    designTab.setAttribute("aria-selected", "false");
    designTab.addEventListener("click", () => {
      tabs.querySelectorAll(".tab").forEach((x) => x.setAttribute("aria-selected", "false"));
      designTab.setAttribute("aria-selected", "true");
      renderDesign();
    });
    tabs.append(designTab);
  } else if (!tb && designTab) {
    const wasOpen = designTab.getAttribute("aria-selected") === "true";
    designTab.remove();
    designTab = null;
    if (wasOpen) tabs.querySelectorAll(".tab")[1]?.click();
  } else if (tb && (force || tb.id !== shownId)) {
    renderDesign();
  }
}

/* ---------- ribbon entries ---------- */

/** Insert › Tables. */
export function insertTablesGroup() {
  const b = cmd("table", t("tbl.cmd"), () => createTable());
  b.title = `${t("tbl.cmd")} (Ctrl+T)`;
  return group(t("tbl.group.tables"), b);
}

/** Home › Styles › Format as Table. */
export function formatAsTableButton() {
  const b = cmd("styles", t("tbl.format"), (anchor) => styleGallery(anchor, null, (n) => createTable(n)));
  return b;
}

function onKey(e) {
  if (document.querySelector(".overlay") || isEditing()) return;
  const focus = document.activeElement;
  if (focus?.closest?.("input, textarea, select")) return;
  if (e.ctrlKey && !e.shiftKey && !e.altKey && e.code === "KeyT") {
    e.preventDefault();
    e.stopPropagation();
    createTable();
  }
}

export function initTables(statusFn) {
  setStatus = statusFn;
  onUpdate((u) => {
    if (!("tables" in u)) return;
    tables = u.tables ?? [];
    const key = JSON.stringify(tables);
    const changed = key !== tablesKey;
    tablesKey = key;
    if (changed) syncTab(true);
  });
  onSelectionChange(() => syncTab());
  document.addEventListener("keydown", onKey, true);
}
