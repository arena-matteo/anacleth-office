// Anacleth Table: inserting and deleting cells, rows and columns (GRD-CEL-017, GRD-KEY-007).
// Home › Cells › Insert / Delete, Ctrl++ and Ctrl+-, and the right-click menus of the grid
// (cells, row and column headers). The core moves everything and adjusts references.
import { backend } from "./bridge.js";
import { ask } from "./dialog.js";
import { copy, paste } from "./edit.js";
import { markEdited } from "./files.js";
import { closePop, popover } from "./format.js";
import { openFormatCells } from "./formatcells.js";
import { t } from "./i18n.js";
import { logger } from "./log.js";
import { columnWidthDialog, hide, rowHeightDialog } from "./sizes.js";
import { contextItems } from "./data.js";
import { applyUpdate, cellPos, COLS, commitPending, getRange, isEditing, ROWS, selectRange } from "./table.js";

const log = logger("structure");
let setStatus = () => {};
const focusGrid = () => document.querySelector(".grid-wrap")?.focus();

/** The selection is whole rows (all columns of the grid) or whole columns. */
const wholeRows = (g) => g.c1 === 0 && g.c2 === COLS - 1;
const wholeCols = (g) => g.r1 === 0 && g.r2 === ROWS - 1;

async function run(kind, g = getRange()) {
  if (!(await commitPending())) return;
  try {
    const r = await backend.tableStructure(kind, g);
    applyUpdate(r.update);
    selectRange(...r.range);
    markEdited();
    setStatus(null);
  } catch (e) {
    const code = String(e);
    const msg = t(`struct.err.${code}`);
    setStatus(msg === `struct.err.${code}` ? t("struct.err.other", { msg: code }) : msg, true);
    log.info(`${kind} refused: ${code}`);
  }
  focusGrid();
}

/** Insert: whole rows/columns directly, otherwise the dialog (shift right/down, row, column). */
export async function insert(dialog = true) {
  const g = getRange();
  if (wholeRows(g)) return run("insertRows", g);
  if (wholeCols(g)) return run("insertCols", g);
  if (!dialog) return run("shiftDown", g);
  const r = await ask({
    title: t("struct.insert.title"),
    choices: [
      { value: "shiftRight", label: t("struct.shiftRight") },
      { value: "shiftDown", label: t("struct.shiftDown") },
      { value: "insertRows", label: t("struct.wholeRow") },
      { value: "insertCols", label: t("struct.wholeCol") },
    ],
    buttons: [
      { id: "cancel", label: t("btn.cancel") },
      { id: "ok", label: t("btn.ok"), primary: true },
    ],
  });
  if (r.button === "ok" && r.choice) await run(r.choice, g);
  else focusGrid();
}

/** Delete: whole rows/columns directly, otherwise the dialog (shift left/up, row, column). */
export async function remove() {
  const g = getRange();
  if (wholeRows(g)) return run("deleteRows", g);
  if (wholeCols(g)) return run("deleteCols", g);
  const r = await ask({
    title: t("struct.delete.title"),
    choices: [
      { value: "shiftLeft", label: t("struct.shiftLeft") },
      { value: "shiftUp", label: t("struct.shiftUp") },
      { value: "deleteRows", label: t("struct.wholeRow") },
      { value: "deleteCols", label: t("struct.wholeCol") },
    ],
    buttons: [
      { id: "cancel", label: t("btn.cancel") },
      { id: "ok", label: t("btn.ok"), primary: true },
    ],
  });
  if (r.button === "ok" && r.choice) await run(r.choice, g);
  else focusGrid();
}

const ICONS = {
  insert: '<rect x="3" y="5" width="18" height="14" rx="1.5"/><path d="M3 12h18M10 5v14"/><path d="M15.5 13.5v5M13 16h5" stroke-width="2"/>',
  delete: '<rect x="3" y="5" width="18" height="14" rx="1.5"/><path d="M3 12h18M10 5v14"/><path d="m13.5 14 4 4m0-4-4 4" stroke-width="2"/>',
};

function menuItem(pop, label, fn, key = "") {
  const x = document.createElement("button");
  x.className = "menu-item";
  x.innerHTML = `<span></span>${key ? `<kbd>${key}</kbd>` : ""}`;
  x.firstChild.textContent = label;
  x.addEventListener("click", () => {
    closePop();
    fn();
  });
  pop.append(x);
}

/** Home › Cells: the Insert and Delete buttons, each with its menu. */
export function structureButtons() {
  return ["insert", "delete"].map((which) => {
    const b = document.createElement("button");
    b.className = "cmd";
    b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${ICONS[which]}</svg><span></span>`;
    b.querySelector("span").textContent = t(`struct.${which}`);
    b.title = t(`struct.${which}.tip`);
    b.addEventListener("mousedown", (e) => e.preventDefault());
    b.addEventListener("click", () =>
      popover(b, (pop) => {
        pop.classList.add("border-pop");
        if (which === "insert") {
          menuItem(pop, t("struct.menu.insertCells"), () => insert(), "Ctrl++");
          menuItem(pop, t("struct.menu.insertRows"), () => run("insertRows", rowsOf(getRange())));
          menuItem(pop, t("struct.menu.insertCols"), () => run("insertCols", colsOf(getRange())));
        } else {
          menuItem(pop, t("struct.menu.deleteCells"), () => remove(), "Ctrl+-");
          menuItem(pop, t("struct.menu.deleteRows"), () => run("deleteRows", rowsOf(getRange())));
          menuItem(pop, t("struct.menu.deleteCols"), () => run("deleteCols", colsOf(getRange())));
        }
      }),
    );
    return b;
  });
}

const rowsOf = (g) => ({ r1: g.r1, c1: 0, r2: g.r2, c2: COLS - 1 });
const colsOf = (g) => ({ r1: 0, c1: g.c1, r2: ROWS - 1, c2: g.c2 });

/* ---------- right-click menus ---------- */

function onContextMenu(e) {
  const cell = e.target.closest?.("#grid td, #grid th");
  if (!cell || isEditing() || document.querySelector(".overlay")) return;
  e.preventDefault();
  const g = getRange();
  const inside = (r, c) => r >= g.r1 && r <= g.r2 && c >= g.c1 && c <= g.c2;
  let kind = "cell";
  if (cell.tagName === "TH") {
    if (cell.classList.contains("corner")) return;
    const cols = cell.dataset.c != null;
    const i = Number(cols ? cell.dataset.c : cell.dataset.r);
    kind = cols ? "cols" : "rows";
    // A header outside the selection selects its row or column first
    const selected = cols ? wholeCols(g) && i >= g.c1 && i <= g.c2 : wholeRows(g) && i >= g.r1 && i <= g.r2;
    if (!selected) {
      if (cols) selectRange(0, i, ROWS - 1, i, false);
      else selectRange(i, 0, i, COLS - 1, false);
    }
  } else {
    const p = cellPos(cell);
    if (!p) return;
    const { r, c } = p;
    if (!inside(r, c)) selectRange(r, c, r, c, false);
  }
  focusGrid();
  popover({ x: e.clientX, y: e.clientY }, (pop) => {
    pop.classList.add("border-pop", "context-menu");
    menuItem(pop, t("ctx.cut"), () => copy(true), "Ctrl+X");
    menuItem(pop, t("ctx.copy"), () => copy(false), "Ctrl+C");
    menuItem(pop, t("ctx.paste"), () => paste(), "Ctrl+V");
    pop.append(Object.assign(document.createElement("div"), { className: "menu-sep" }));
    if (kind === "rows") {
      menuItem(pop, t("struct.menu.insertRows"), () => run("insertRows"), "Ctrl++");
      menuItem(pop, t("struct.menu.deleteRows"), () => run("deleteRows"), "Ctrl+-");
      pop.append(Object.assign(document.createElement("div"), { className: "menu-sep" }));
      menuItem(pop, t("size.rowheight"), rowHeightDialog);
      menuItem(pop, t("size.hiderows"), () => hide(false, true), "Ctrl+9");
      menuItem(pop, t("size.unhiderows"), () => hide(false, false), "Ctrl+Shift+9");
    } else if (kind === "cols") {
      menuItem(pop, t("struct.menu.insertCols"), () => run("insertCols"), "Ctrl++");
      menuItem(pop, t("struct.menu.deleteCols"), () => run("deleteCols"), "Ctrl+-");
      pop.append(Object.assign(document.createElement("div"), { className: "menu-sep" }));
      menuItem(pop, t("size.colwidth"), columnWidthDialog);
      menuItem(pop, t("size.hidecols"), () => hide(true, true), "Ctrl+0");
      menuItem(pop, t("size.unhidecols"), () => hide(true, false), "Ctrl+Shift+0");
    } else {
      menuItem(pop, t("struct.menu.insert"), () => insert(), "Ctrl++");
      menuItem(pop, t("struct.menu.delete"), () => remove(), "Ctrl+-");
      pop.append(Object.assign(document.createElement("div"), { className: "menu-sep" }));
      contextItems(pop);
    }
    pop.append(Object.assign(document.createElement("div"), { className: "menu-sep" }));
    menuItem(pop, t("fc.menu"), () => openFormatCells(), "Ctrl+1");
  });
}

/* ---------- keys ---------- */

function onKey(e) {
  if (!e.ctrlKey || e.altKey || e.metaKey) return;
  const plus = e.key === "+" || (e.shiftKey && (e.key === "=" || e.code === "Equal")) || e.code === "NumpadAdd";
  const minus = e.key === "-" || e.code === "NumpadSubtract";
  if (!plus && !minus) return;
  // As the other shortcuts: not while typing in a cell or a field (WebKitGTK often leaves the
  // focus on the page, not on the grid, after a click on a header or a menu)
  const focus = document.activeElement;
  const typing = isEditing() || focus?.closest?.("input, textarea, select, [contenteditable=true]");
  log.trace(`Ctrl+${e.key} (${e.code})${typing ? " while typing" : ""}`);
  if (typing || document.querySelector(".overlay")) return;
  if (plus) {
    e.preventDefault();
    insert();
  } else {
    e.preventDefault();
    remove();
  }
}

export function initStructure(statusFn) {
  setStatus = statusFn;
  document.getElementById("grid")?.addEventListener("contextmenu", onContextMenu);
  // Capture phase, as the other shortcuts: nothing on the way can swallow the keys
  document.addEventListener("keydown", onKey, true);
}
