// Anacleth Table: data tools (stage 6c). Sort A→Z / Z→A (GRD-DAT-001), AutoFilter with its
// drop-downs, value lists and conditions (GRD-DAT-004/005/007), freeze panes (GRD-DAT-015)
// and the find bar with Replace (GRD-DAT-014).
import { backend } from "./bridge.js";
import { ask } from "./dialog.js";
import { markEdited } from "./files.js";
import { closePop, popover } from "./format.js";
import { t } from "./i18n.js";
import { logger } from "./log.js";
import { activate } from "./sheets.js";
import {
  COLS, ROWS, addCellDecorator, cellElement, applyFreeze, applyUpdate, cellView, colName, commitPending, getActive, getFreeze,
  getRange, getSheets, isEditing, onUpdate, repaint, selectRange,
} from "./table.js";

const log = logger("data");
let setStatus = () => {};
const $ = (id) => document.getElementById(id);
const wrap = () => document.querySelector(".grid-wrap");
const focusGrid = () => wrap()?.focus();
const corners = (g) => [g.r1, g.c1, g.r2, g.c2];

function message(code, prefix) {
  const msg = t(`${prefix}.${code}`);
  setStatus(msg === `${prefix}.${code}` ? String(code) : msg, true);
}

/* ---------- small building blocks ---------- */

function el(tag, props = {}, ...kids) {
  const x = Object.assign(document.createElement(tag), props);
  x.append(...kids.filter((k) => k != null));
  return x;
}

function menuItem(pop, label, fn, key = "", disabled = false) {
  const x = el("button", { className: "menu-item", disabled });
  x.innerHTML = `<span></span>${key ? `<kbd>${key}</kbd>` : ""}`;
  x.firstChild.textContent = label;
  x.addEventListener("click", () => {
    closePop();
    fn();
  });
  pop.append(x);
  return x;
}

const sep = () => el("div", { className: "menu-sep" });

/** A sheet with fields; resolves with the id of the button pressed ("cancel" on Esc). */
function sheetDialog(title, body, buttons, cls = "") {
  return new Promise((resolve) => {
    const overlay = el("div", { className: "overlay" });
    const box = el("section", { className: `dialog ${cls}` });
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-modal", "true");
    const row = el("div", { className: "row" }, el("span", { className: "spacer" }));
    const done = (id) => {
      overlay.remove();
      resolve(id);
    };
    for (const b of buttons) {
      const x = el("button", { textContent: b.label, className: b.primary ? "primary" : "" });
      x.addEventListener("click", () => done(b.id));
      row.append(x);
    }
    box.append(el("h2", { textContent: title }), body, row);
    overlay.append(box);
    overlay.addEventListener("keydown", (e) => {
      e.stopPropagation();
      if (e.key === "Escape") done("cancel");
      if (e.key === "Enter" && e.target.tagName !== "BUTTON") {
        e.preventDefault();
        done(buttons.find((b) => b.primary)?.id ?? "ok");
      }
    });
    document.body.append(overlay);
    (box.querySelector("input, select") ?? box.querySelector("button.primary"))?.focus();
  });
}

const OKCANCEL = () => [
  { id: "cancel", label: t("btn.cancel") },
  { id: "ok", label: t("btn.ok"), primary: true },
];

/* ---------- sort (GRD-DAT-001) ---------- */

export async function sort(descending, scope = "auto") {
  if (!(await commitPending())) return;
  const g = getRange();
  const a = getActive();
  try {
    const r = await backend.tableSort(g, a.row, a.col, descending, scope);
    applyUpdate(r.update);
    selectRange(...corners(g), false);
    markEdited();
    setStatus(null);
  } catch (e) {
    const code = String(e);
    if (code === "ASK") {
      const r = await ask({
        title: t("sort.ask.title"),
        text: t("sort.ask.text"),
        choices: [
          { value: "expand", label: t("sort.ask.expand") },
          { value: "selection", label: t("sort.ask.selection") },
        ],
        buttons: [
          { id: "cancel", label: t("btn.cancel") },
          { id: "ok", label: t("sort.cmd"), primary: true },
        ],
      });
      if (r.button === "ok") return sort(descending, r.choice);
    } else {
      message(code, "sort.err");
    }
  }
  focusGrid();
}

/* ---------- AutoFilter (GRD-DAT-004/005/007) ---------- */

let filters = []; // FilterViews of the active sheet: its AutoFilter and its tables
let filterKey = "";
const pressed = new Set(); // ribbon buttons showing whether a filter is on

/** The filter whose header row holds the cell. */
const headerFilter = (r, c) => filters.find((f) => r === f.range[0] && c >= f.range[1] && c <= f.range[3]) ?? null;
const isHeader = (r, c) => Boolean(headerFilter(r, c));
const criteriaOf = (r, c) => headerFilter(r, c)?.columns.find((x) => x[0] === c)?.[1] ?? null;

function headerCells(list) {
  const out = [];
  for (const f of list) for (let c = f.range[1]; c <= Math.min(f.range[3], COLS - 1); c++) if (f.range[0] < ROWS) out.push([f.range[0], c]);
  return out;
}

const FILTER_ICONS = {
  plain: '<path d="M4 6l4 4 4-4"/>',
  filtered: '<path d="M2.5 3.5h11l-4.2 5v4l-2.6 1.3V8.5z"/>',
};

/** The drop-down button drawn in a header cell of a filter. */
function decorate(r, c, td) {
  const f = headerFilter(r, c);
  if (!f) return;
  td.classList.add("flt-head");
  const btn = el("span", { className: "flt-btn" });
  const crit = criteriaOf(r, c);
  const sorted = f.sort && f.sort[0] === c;
  btn.classList.toggle("on", Boolean(crit));
  btn.innerHTML = `<svg viewBox="0 0 16 16" aria-hidden="true">${crit ? FILTER_ICONS.filtered : FILTER_ICONS.plain}${sorted && !crit && f.sort[1] ? '<path d="M8 13V5" stroke-width="1"/>' : ""}</svg>`;
  btn.title = crit ? t("filter.btn.on", { col: colName(c) }) : t("filter.btn", { col: colName(c) });
  btn.addEventListener("mousedown", (e) => {
    e.preventDefault();
    e.stopPropagation();
  });
  btn.addEventListener("click", (e) => {
    e.stopPropagation();
    openFilterMenu(r, c, btn);
  });
  td.append(btn);
}

function showFilter(list) {
  const key = JSON.stringify(list ?? []);
  if (key === filterKey) return;
  const old = filters;
  filters = list ?? [];
  filterKey = key;
  for (const [r, c] of [...headerCells(old), ...headerCells(filters)]) repaint(r, c);
  for (const b of pressed) b.setAttribute("aria-pressed", String(filters.length > 0));
  const active = filters.find((f) => f.columns.length);
  if (active) setStatus(t("filter.count", { n: active.shown, m: active.total }));
  else if (old.some((f) => f.columns?.length)) setStatus(null);
}

async function filterAction(action) {
  if (!(await commitPending())) return;
  const g = getRange();
  try {
    applyUpdate(await backend.tableFilter(action, g));
    markEdited();
  } catch (e) {
    message(String(e), "filter.err");
  }
  focusGrid();
}

export const toggleFilter = () => filterAction("toggle");
const clearFilter = () => filterAction("clear");
const reapplyFilter = () => filterAction("reapply");

async function setColumn(row, col, criteria) {
  try {
    applyUpdate(await backend.tableFilterSet(row, col, criteria));
    markEdited();
  } catch (e) {
    message(String(e), "filter.err");
  }
  focusGrid();
}

/** Sorts by a column of a filter from its drop-down. */
function sortColumn(f, col, descending) {
  const [r1, , r2] = f.range;
  const row = Math.min(r1 + 1, r2);
  selectRange(row, col, row, col, false);
  sort(descending);
}

const CONDITION_OPS = {
  text: ["eq", "ne", "begins", "ends", "contains", "notContains"],
  number: ["eq", "ne", "gt", "ge", "lt", "le", "between", "top10", "above", "below"],
};

/** The drop-down of a filter column: sort, clear, conditions, search and the checklist. */
async function openFilterMenu(row, col, anchor) {
  if (!(await commitPending())) return;
  const f = headerFilter(row, col);
  if (!f) return;
  let list;
  try {
    list = await backend.tableFilterList(row, col);
  } catch (e) {
    return message(String(e), "filter.err");
  }
  const kind = list.kind === "text" ? "text" : "number";
  const head = cellView(row, col)?.display || colName(col);
  popover(anchor, (pop) => {
    pop.classList.add("filter-pop");
    menuItem(pop, t(kind === "text" ? "sort.az" : "sort.small"), () => sortColumn(f, col, false));
    menuItem(pop, t(kind === "text" ? "sort.za" : "sort.large"), () => sortColumn(f, col, true));
    pop.append(sep());
    menuItem(pop, t("filter.clearcol", { name: head }), () => setColumn(row, col, null), "", !list.criteria);
    // Conditions submenu, opened in place
    const sub = el("div", { className: "flt-sub hidden" });
    const toggle = el("button", { className: "menu-item flt-subhead" });
    toggle.innerHTML = `<span></span><kbd>›</kbd>`;
    toggle.firstChild.textContent = t(`filter.${list.kind === "date" ? "date" : kind}filters`);
    toggle.addEventListener("click", () => {
      sub.classList.toggle("hidden");
      toggle.classList.toggle("open");
    });
    for (const op of CONDITION_OPS[kind]) {
      menuItem(sub, t(`filter.op.${op}`) + (["top10", "above", "below"].includes(op) ? "" : "…"), () => conditionDialog(row, col, op, kind, list, head));
    }
    menuItem(sub, t("filter.custom"), () => conditionDialog(row, col, null, kind, list, head));
    pop.append(toggle, sub, sep());

    // Search and checklist
    const search = el("input", { type: "search", className: "flt-search", placeholder: t("filter.search") });
    const box = el("div", { className: "flt-list" });
    const all = el("label", { className: "flt-item all" }, el("input", { type: "checkbox" }), el("span", { textContent: t("filter.selectall") }));
    const items = list.values.map(([v, on]) => {
      const lab = el("label", { className: "flt-item" }, el("input", { type: "checkbox", checked: on }), el("span", { textContent: v }));
      lab.dataset.value = v;
      return lab;
    });
    if (list.blanks != null) {
      const lab = el("label", { className: "flt-item" }, el("input", { type: "checkbox", checked: list.blanks }), el("span", { textContent: t("filter.blanks") }));
      lab.dataset.blank = "1";
      items.push(lab);
    }
    const visible = () => items.filter((x) => !x.classList.contains("hidden"));
    const syncAll = () => {
      const v = visible();
      const n = v.filter((x) => x.firstChild.checked).length;
      all.firstChild.checked = n > 0 && n === v.length;
      all.firstChild.indeterminate = n > 0 && n < v.length;
      ok.disabled = !items.some((x) => !x.classList.contains("hidden") && x.firstChild.checked);
    };
    all.firstChild.addEventListener("change", () => {
      for (const x of visible()) x.firstChild.checked = all.firstChild.checked;
      syncAll();
    });
    box.append(all, ...items);
    if (list.truncated) box.append(el("div", { className: "flt-note", textContent: t("filter.truncated") }));
    box.addEventListener("change", (e) => {
      if (e.target !== all.firstChild) syncAll();
    });
    search.addEventListener("input", () => {
      const q = search.value.trim().toLowerCase();
      for (const x of items) x.classList.toggle("hidden", Boolean(q) && (x.dataset.blank || !x.dataset.value.toLowerCase().includes(q)));
      // A search checks what it finds, as in the reference
      if (q) for (const x of items) x.firstChild.checked = !x.classList.contains("hidden");
      syncAll();
    });
    const ok = el("button", { className: "primary", textContent: t("btn.ok") });
    const cancel = el("button", { textContent: t("btn.cancel") });
    cancel.addEventListener("click", () => {
      closePop();
      focusGrid();
    });
    ok.addEventListener("click", () => {
      const searching = Boolean(search.value.trim());
      const chosen = items.filter((x) => x.firstChild.checked && (!searching || !x.classList.contains("hidden")));
      const everything = !searching && chosen.length === items.length && !list.truncated;
      closePop();
      if (everything) {
        if (list.criteria) setColumn(row, col, null);
        else focusGrid();
        return;
      }
      setColumn(row, col, {
        type: "values",
        values: chosen.filter((x) => !x.dataset.blank).map((x) => x.dataset.value),
        blanks: chosen.some((x) => x.dataset.blank),
      });
    });
    pop.append(search, box, el("div", { className: "row flt-buttons" }, el("span", { className: "spacer" }), cancel, ok));
    syncAll();
    setTimeout(() => search.focus());
  });
}

/** Custom filter (two conditions), Top 10, between, above/below average. */
async function conditionDialog(row, col, op, kind, list, head) {
  if (op === "above" || op === "below") return setColumn(row, col, { type: "average", above: op === "above" });
  if (op === "top10") return top10Dialog(row, col);
  const ops = [...CONDITION_OPS[kind].filter((o) => !["between", "top10", "above", "below"].includes(o)), ...(kind === "number" ? ["begins", "ends", "contains", "notContains"] : [])];
  const current = list.criteria?.type === "custom" ? list.criteria : null;
  const first = op === "between" ? { op: "ge", value: "" } : current?.conds[0] ?? { op: op ?? "eq", value: "" };
  const second = op === "between" ? { op: "le", value: "" } : current?.conds[1] ?? { op: "", value: "" };
  const values = el("datalist", { id: "flt-values" }, ...list.values.slice(0, 500).map(([v]) => el("option", { value: v })));
  const line = (c, allowNone) => {
    const sel = el("select", { className: "flt-op" });
    if (allowNone) sel.append(el("option", { value: "", textContent: "" }));
    for (const o of ops) sel.append(el("option", { value: o, textContent: t(`filter.op.${o}`), selected: o === c.op }));
    const input = el("input", { type: "text", className: "flt-val", value: c.value });
    input.setAttribute("list", "flt-values");
    return { row: el("div", { className: "flt-cond" }, sel, input), sel, input };
  };
  const a = line(first, false);
  const b = line(second, true);
  const name = `flt-join-${Date.now()}`;
  const and = el("label", { className: "check" }, el("input", { type: "radio", name, checked: op === "between" || (current?.and ?? true) }), el("span", { textContent: t("filter.and") }));
  const or = el("label", { className: "check" }, el("input", { type: "radio", name, checked: !(op === "between" || (current?.and ?? true)) }), el("span", { textContent: t("filter.or") }));
  const body = el(
    "div",
    { className: "flt-dialog-body" },
    el("p", { className: "muted", textContent: t("filter.custom.show", { name: head }) }),
    a.row,
    el("div", { className: "flt-join" }, and, or),
    b.row,
    el("p", { className: "muted small", textContent: t("filter.custom.hint") }),
    values,
  );
  if ((await sheetDialog(t("filter.custom.title"), body, OKCANCEL(), "flt-dialog")) !== "ok") return focusGrid();
  const conds = [{ op: a.sel.value, value: a.input.value }];
  if (b.sel.value) conds.push({ op: b.sel.value, value: b.input.value });
  setColumn(row, col, { type: "custom", and: and.firstChild.checked, conds });
}

async function top10Dialog(row, col) {
  const which = el("select", {}, el("option", { value: "top", textContent: t("filter.top.top") }), el("option", { value: "bottom", textContent: t("filter.top.bottom") }));
  const count = el("input", { type: "number", value: "10", min: "1", max: "500" });
  const unit = el("select", {}, el("option", { value: "items", textContent: t("filter.top.items") }), el("option", { value: "percent", textContent: t("filter.top.percent") }));
  const body = el("div", { className: "flt-cond" }, which, count, unit);
  if ((await sheetDialog(t("filter.top.title"), body, OKCANCEL(), "flt-dialog")) !== "ok") return focusGrid();
  const n = Number(count.value);
  if (!Number.isFinite(n) || n <= 0) return message("BAD_TOP", "filter.err");
  setColumn(row, col, { type: "top", top: which.value === "top", percent: unit.value === "percent", count: n });
}

/* ---------- freeze panes (GRD-DAT-015) ---------- */

async function freezeAt(rows, cols) {
  if (!(await commitPending())) return;
  const f = await backend.tableFreeze(rows, cols).catch(() => null);
  applyFreeze(f);
  if (f) wrap().scrollTo({ top: 0, left: 0 });
  log.debug(`freeze ${JSON.stringify(f)}`);
  focusGrid();
}

function freezePanes() {
  const a = getActive();
  if (getFreeze()) return freezeAt(0, 0);
  if (a.row === 0 && a.col === 0) return setStatus(t("freeze.hint"), true);
  freezeAt(a.row, a.col);
}

/* ---------- find and replace (GRD-DAT-014) ---------- */

const find = { bar: null, what: null, with: null, count: null, replace: false, opts: { workbook: false, byCols: false, values: false, matchCase: false, whole: false }, timer: null };

const findOpts = () => ({ what: find.what.value, ...find.opts });

async function matches() {
  if (!find.what.value) return [];
  return backend.tableFind(findOpts()).catch(() => []);
}

async function refreshCount() {
  const list = await matches();
  find.count.textContent = find.what.value ? t(list.length === 1 ? "find.one" : "find.count", { n: list.length >= 10000 ? "10000+" : list.length }) : "";
  find.bar.classList.toggle("none", Boolean(find.what.value) && list.length === 0);
  return list;
}

/** Position in search order of a match or of the active cell (sheets in tab order). */
function orderKey(sheetId, r, c) {
  const tabs = getSheets().sheets.map((s) => s.id);
  const s = find.opts.workbook ? tabs.indexOf(sheetId) : 0;
  return find.opts.byCols ? [s, c, r] : [s, r, c];
}
const before = (a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2];

async function goToMatch(m) {
  if (m.sheet !== getSheets().active) await activate(m.sheet);
  selectRange(m.row, m.col, m.row, m.col);
}

/** Find Next (`back`: Find Previous), wrapping around with a notice. */
async function findNext(back = false) {
  if (!(await commitPending())) return;
  const list = await refreshCount();
  if (!list.length) {
    if (find.what.value) setStatus(t("find.none"), true);
    return;
  }
  const a = getActive();
  const here = orderKey(getSheets().active, a.row, a.col);
  const keyed = list.map((m) => [orderKey(m.sheet, m.row, m.col), m]);
  let i = back ? keyed.findLastIndex(([k]) => before(k, here) < 0) : keyed.findIndex(([k]) => before(k, here) > 0);
  let wrapped = false;
  if (i < 0) {
    i = back ? keyed.length - 1 : 0;
    wrapped = true;
  }
  await goToMatch(keyed[i][1]);
  setStatus(wrapped ? t("find.wrapped") : t("find.at", { i: i + 1, n: list.length }));
}

async function replaceOne() {
  if (!(await commitPending())) return;
  const list = await matches();
  const a = getActive();
  const id = getSheets().active;
  if (list.some((m) => m.sheet === id && m.row === a.row && m.col === a.col)) {
    const r = await backend.tableReplace(findOpts(), find.with.value, [id, a.row, a.col]);
    applyUpdate(r.update);
    if (r.count) markEdited();
    if (r.refused) setStatus(t("find.refused"), true);
  }
  await findNext();
}

async function replaceAll() {
  if (!(await commitPending())) return;
  if (!find.what.value) return;
  const r = await backend.tableReplace(findOpts(), find.with.value, null);
  applyUpdate(r.update);
  if (r.count) markEdited();
  setStatus(r.count ? t("find.replaced", { n: r.count }) + (r.refused ? ` ${t("find.refused")}` : "") : t("find.none"), !r.count);
  refreshCount();
}

/** Find All: the matches in a list; a click selects the cell. */
async function findAll(anchor) {
  const list = await refreshCount();
  popover(anchor, (pop) => {
    pop.classList.add("find-all");
    pop.append(el("div", { className: "pal-label", textContent: t(list.length === 1 ? "find.one" : "find.count", { n: list.length }) }));
    const table = el("div", { className: "find-list" });
    table.append(el("div", { className: "find-row head" }, ...["find.col.sheet", "find.col.cell", "find.col.value", "find.col.formula"].map((k) => el("span", { textContent: t(k) }))));
    for (const m of list.slice(0, 1000)) {
      const row = el("button", { className: "find-row" }, el("span", { textContent: m.name }), el("span", { textContent: m.cell }), el("span", { textContent: m.value }), el("span", { textContent: m.formula }));
      row.addEventListener("click", () => goToMatch(m));
      table.append(row);
    }
    pop.append(table);
  });
}

function optionsMenu(anchor) {
  popover(anchor, (pop) => {
    pop.classList.add("find-opts");
    const radio = (key, label, values) => {
      pop.append(el("div", { className: "pal-label", textContent: label }));
      for (const [v, text] of values) {
        const x = el("button", { className: "menu-item" });
        x.innerHTML = `<span></span><kbd>${find.opts[key] === v ? "✓" : ""}</kbd>`;
        x.firstChild.textContent = text;
        x.addEventListener("click", () => {
          find.opts[key] = v;
          closePop();
          refreshCount();
          find.what.focus();
        });
        pop.append(x);
      }
    };
    radio("workbook", t("find.within"), [[false, t("find.sheet")], [true, t("find.workbook")]]);
    radio("byCols", t("find.search"), [[false, t("find.byrows")], [true, t("find.bycols")]]);
    radio("values", t("find.lookin"), [[false, t("find.formulas")], [true, t("find.values")]]);
    pop.append(sep());
    for (const key of ["matchCase", "whole"]) {
      const x = el("button", { className: "menu-item" });
      x.innerHTML = `<span></span><kbd>${find.opts[key] ? "✓" : ""}</kbd>`;
      x.firstChild.textContent = t(`find.${key}`);
      x.addEventListener("click", () => {
        find.opts[key] = !find.opts[key];
        closePop();
        refreshCount();
        find.what.focus();
      });
      pop.append(x);
    }
  });
}

const ICON = (d) => `<svg viewBox="0 0 16 16" aria-hidden="true">${d}</svg>`;

function buildFindBar() {
  const bar = el("div", { className: "find-bar hidden", role: "search" });
  const seg = el("div", { className: "seg" });
  const modeBtn = (replace) => {
    const b = el("button", { className: "seg-btn", textContent: t(replace ? "find.mode.replace" : "find.mode.find") });
    b.addEventListener("click", () => openFind(replace));
    return b;
  };
  seg.append(modeBtn(false), modeBtn(true));
  const field = (ph, icon) => {
    const input = el("input", { type: "text", placeholder: ph, spellcheck: false });
    return { wrap: el("label", { className: "find-field" }, el("span", { className: "find-icon", innerHTML: ICON(icon) }), input), input };
  };
  const what = field(t("find.what"), '<circle cx="6.8" cy="6.8" r="4.3"/><path d="m10 10 3.6 3.6"/>');
  const repl = field(t("find.with"), '<path d="M3 5h8l-2-2M13 11H5l2 2"/>');
  find.what = what.input;
  find.with = repl.input;
  find.count = el("span", { className: "find-count" });
  const iconBtn = (title, d, fn) => {
    const b = el("button", { className: "find-icon-btn", title, innerHTML: ICON(d) });
    b.addEventListener("click", fn);
    return b;
  };
  const opts = iconBtn(t("find.options"), '<circle cx="8" cy="8" r="2"/><path d="M8 1.5v2M8 12.5v2M1.5 8h2M12.5 8h2M3.4 3.4l1.4 1.4M11.2 11.2l1.4 1.4M3.4 12.6l1.4-1.4M11.2 4.8l1.4-1.4"/>', (e) => optionsMenu(e.currentTarget));
  const prev = iconBtn(t("find.prev"), '<path d="M10 3 5 8l5 5"/>', () => findNext(true));
  const next = iconBtn(t("find.next"), '<path d="m6 3 5 5-5 5"/>', () => findNext(false));
  const all = el("button", { className: "find-text-btn", textContent: t("find.all") });
  all.addEventListener("click", (e) => findAll(e.currentTarget));
  const doneBtn = el("button", { className: "find-text-btn", textContent: t("find.done") });
  doneBtn.addEventListener("click", closeFind);
  const one = el("button", { className: "find-text-btn", textContent: t("find.replace") });
  one.addEventListener("click", replaceOne);
  const every = el("button", { className: "find-text-btn", textContent: t("find.replaceall") });
  every.addEventListener("click", replaceAll);
  const row1 = el("div", { className: "find-row1" }, seg, what.wrap, find.count, el("span", { className: "seg nav" }, prev, next), opts, all, doneBtn);
  const row2 = el("div", { className: "find-row2" }, el("span", { className: "find-pad" }), repl.wrap, one, every);
  bar.append(row1, row2);
  const keys = (e) => {
    e.stopPropagation();
    if (e.key === "Escape") {
      e.preventDefault();
      closeFind();
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (e.target === find.with && !e.shiftKey) replaceOne();
      else findNext(e.shiftKey);
    }
  };
  find.what.addEventListener("keydown", keys);
  find.with.addEventListener("keydown", keys);
  find.what.addEventListener("input", () => {
    clearTimeout(find.timer);
    find.timer = setTimeout(refreshCount, 200);
  });
  find.bar = bar;
  document.querySelector(".formula-bar").after(bar);
}

function openFind(replace) {
  find.replace = replace;
  find.bar.classList.remove("hidden");
  find.bar.classList.toggle("replace", replace);
  find.bar.querySelectorAll(".seg-btn").forEach((b, i) => b.setAttribute("aria-pressed", String(i === (replace ? 1 : 0))));
  // The selected cell's text as a start, as in the reference, when the field is empty
  if (!find.what.value) {
    const a = getActive();
    const v = cellView(a.row, a.col);
    if (v?.display && !v.input.startsWith("=")) find.what.value = v.display;
  }
  find.what.focus();
  find.what.select();
  refreshCount();
}

function closeFind() {
  find.bar.classList.add("hidden");
  setStatus(null);
  focusGrid();
}

/* ---------- ribbon ---------- */

const ICONS = {
  az: '<path d="M5 19V5m-3 11 3 3 3-3"/><path d="M12 10l2.2-6h.6L17 10m-4.3-2h3.6M12.5 14H17l-4.5 6H17"/>',
  za: '<path d="M5 19V5m-3 11 3 3 3-3"/><path d="M12.5 4H17l-4.5 6H17M12 20l2.2-6h.6L17 20m-4.3-2h3.6"/>',
  filter: '<path d="M4 5h16l-6 7.5V18l-4 2v-7.5z"/>',
  clear: '<path d="M4 5h11l-4.5 5.5V16l-3 1.5v-7z"/><path d="m15 14 5 5m0-5-5 5"/>',
  reapply: '<path d="M4 5h11l-4.5 5.5V16l-3 1.5v-7z"/><path d="M20 15a4 4 0 1 1-1.2-2.8M20 11v3h-3"/>',
  freeze: '<rect x="3.5" y="4" width="17" height="16" rx="1.5"/><path d="M3.5 9h17M9 4v16"/><path d="M5 6.5h2.5" stroke-width="2.2"/>',
  find: '<circle cx="10.5" cy="10.5" r="6"/><path d="m15 15 5 5"/>',
  sortfilter: '<path d="M5 19V5m-3 11 3 3 3-3"/><path d="M11 5h10l-4 5v5l-2 1v-6z"/>',
};

function cmd(icon, label, fn, small = false) {
  const b = el("button", { className: "cmd" });
  b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${ICONS[icon]}</svg><span></span>`;
  b.querySelector("span").textContent = label;
  b.addEventListener("mousedown", (e) => e.preventDefault());
  b.addEventListener("click", fn);
  if (small) b.classList.add("small");
  return b;
}

function group(label, ...kids) {
  const g = el("div", { className: "group" });
  g.append(el("div", { className: "cmds" }, ...kids));
  g.insertAdjacentHTML("beforeend", `<span class="label"></span>`);
  g.lastChild.textContent = label;
  return g;
}

function filterButton() {
  const b = cmd("filter", t("filter.cmd"), toggleFilter);
  b.title = `${t("filter.cmd")} (${t("key.ctrlShiftL")})`;
  b.setAttribute("aria-pressed", String(filters.length > 0));
  pressed.add(b);
  // Forget buttons of ribbon tabs no longer shown
  for (const x of pressed) if (!x.isConnected && x !== b) pressed.delete(x);
  return b;
}

/** Data › Sort & Filter. */
export function sortFilterGroup() {
  return group(
    t("group.sortfilter"),
    cmd("az", t("sort.az.short"), () => sort(false)),
    cmd("za", t("sort.za.short"), () => sort(true)),
    filterButton(),
    el("div", { className: "stack" }, cmd("clear", t("filter.clear"), clearFilter, true), cmd("reapply", t("filter.reapply"), reapplyFilter, true)),
  );
}

/** View › Window: freeze panes. */
export function windowGroup() {
  const b = cmd("freeze", t("freeze.cmd"), () =>
    popover(b, (pop) => {
      pop.classList.add("border-pop");
      menuItem(pop, getFreeze() ? t("freeze.off") : t("freeze.panes"), freezePanes);
      menuItem(pop, t("freeze.toprow"), () => freezeAt(1, 0));
      menuItem(pop, t("freeze.firstcol"), () => freezeAt(0, 1));
    }),
  );
  return group(t("group.window"), b);
}

/** Home › Editing › Sort & Filter menu. */
export function sortFilterMenuButton() {
  const b = cmd("sortfilter", t("editing.sortfilter"), () =>
    popover(b, (pop) => {
      pop.classList.add("border-pop");
      menuItem(pop, t("sort.az"), () => sort(false));
      menuItem(pop, t("sort.za"), () => sort(true));
      pop.append(sep());
      menuItem(pop, filters.length ? t("filter.off") : t("filter.cmd"), toggleFilter, t("key.ctrlShiftL"));
      menuItem(pop, t("filter.clear"), clearFilter, "", !filters.some((f) => f.columns.length));
      menuItem(pop, t("filter.reapply"), reapplyFilter, "Ctrl+Alt+L", !filters.length);
    }),
  );
  return b;
}

/** Home › Editing › Find & Select menu items (Go To comes from edittools). */
export function findMenuItems(pop) {
  menuItem(pop, t("find.menu.find"), () => openFind(false), "Ctrl+F");
  menuItem(pop, t("find.menu.replace"), () => openFind(true), "Ctrl+H");
}

/** Sort items for the cells' right-click menu. */
export function contextItems(pop) {
  menuItem(pop, t("sort.az"), () => sort(false));
  menuItem(pop, t("sort.za"), () => sort(true));
  const a = getActive();
  if (isHeader(a.row, a.col)) menuItem(pop, t("filter.clearcol", { name: cellView(a.row, a.col)?.display || colName(a.col) }), () => setColumn(a.row, a.col, null), "", !criteriaOf(a.row, a.col));
}

/* ---------- keys ---------- */

function onKey(e) {
  if (document.querySelector(".overlay")) return;
  const focus = document.activeElement;
  const inField = focus?.closest?.("input, textarea, select, [contenteditable=true]");
  const ctrl = e.ctrlKey && !e.metaKey;
  let action = null;
  if (ctrl && !e.altKey && e.code === "KeyF") action = () => openFind(false);
  else if (ctrl && !e.altKey && e.code === "KeyH") action = () => openFind(true);
  else if (e.key === "F4" && e.shiftKey && !e.ctrlKey && !e.altKey) action = () => (find.what.value ? findNext(false) : openFind(false));
  else if (!isEditing() && !inField) {
    if (ctrl && e.shiftKey && !e.altKey && e.code === "KeyL") action = toggleFilter;
    else if (ctrl && e.altKey && !e.shiftKey && e.code === "KeyL") action = reapplyFilter;
    else if (e.altKey && !e.ctrlKey && e.key === "ArrowDown") {
      const a = getActive();
      if (isHeader(a.row, a.col)) {
        const btn = cellElement(a.row, a.col)?.querySelector(".flt-btn");
        if (btn) action = () => openFilterMenu(a.row, a.col, btn);
      }
    }
  }
  if (!action) return;
  if (isEditing() && !(ctrl && (e.code === "KeyF" || e.code === "KeyH"))) return;
  e.preventDefault();
  e.stopPropagation();
  action();
}

export function initData(statusFn) {
  setStatus = statusFn;
  addCellDecorator(decorate);
  onUpdate((u) => {
    if ("filters" in u) showFilter(u.filters);
    if (find.bar && !find.bar.classList.contains("hidden") && find.what.value) refreshCount();
  });
  buildFindBar();
  document.addEventListener("keydown", onKey, true);
}
