// Anacleth Table: the sheet tab bar (GRD-UI-004, GRD-SHT-001…005, 007). Click shows a
// sheet, double-click renames it, dragging a tab moves it (Ctrl+drag copies), the context
// menu inserts, deletes, renames, moves or copies, colors, hides and unhides. Keyboard:
// Ctrl+Page Down / Page Up, Shift+F11.
import { backend } from "./bridge.js";
import { ask } from "./dialog.js";
import { markEdited } from "./files.js";
import { closePop, palette, popover, tint } from "./format.js";
import { t } from "./i18n.js";
import { logger } from "./log.js";
import { applyUpdate, commitPending, getSheets, isEditing, onSheets } from "./table.js";

const log = logger("sheets");
let bar; // the tab strip
let setStatus = () => {};
const focusGrid = () => document.querySelector(".grid-wrap")?.focus();

const visible = (s) => !s.state;
const current = () => {
  const { sheets, active } = getSheets();
  return sheets.find((s) => s.id === active);
};

/** Sends a change of the sheets to the core and shows the result. */
async function run(op, edits = true) {
  if (!(await commitPending())) return false;
  try {
    applyUpdate(await backend.tableSheet(op));
    if (edits) markEdited();
    return true;
  } catch (e) {
    const code = String(e);
    const msg = t(`sheet.err.${code}`);
    setStatus(msg === `sheet.err.${code}` ? code : msg, true);
    log.info(`sheet ${op.action} refused: ${code}`);
    return false;
  } finally {
    focusGrid();
  }
}

export const activate = (id) => run({ action: "activate", id }, false);

/** Next (+1) or previous (-1) visible sheet (Ctrl+Page Down / Up). */
function step(dir) {
  const { sheets, active } = getSheets();
  const shown = sheets.filter(visible);
  const i = shown.findIndex((s) => s.id === active);
  const next = shown[i + dir];
  if (next) activate(next.id);
}

function addSheet(before = false) {
  const { sheets, active } = getSheets();
  const i = sheets.findIndex((s) => s.id === active);
  return run({ action: "add", at: before ? i : i + 1 });
}

async function deleteSheet(s) {
  if (!s.blank) {
    const r = await ask({
      title: t("sheet.delete.title", { name: s.name }),
      text: t("sheet.delete.text"),
      buttons: [
        { id: "cancel", label: t("btn.cancel") },
        { id: "delete", label: t("sheet.delete.ok"), primary: true },
      ],
    });
    if (r.button !== "delete") return focusGrid();
  }
  run({ action: "delete", id: s.id });
}

/** Renames in place: the tab becomes a text field (Enter confirms, Esc cancels). */
function rename(s) {
  const tab = bar.querySelector(`[data-id="${s.id}"]`);
  if (!tab) return;
  const field = document.createElement("input");
  field.className = "sheet-tab-edit";
  field.value = s.name;
  field.maxLength = 31;
  field.spellcheck = false;
  field.size = Math.max(4, s.name.length + 1);
  tab.replaceChildren(field);
  field.focus();
  field.select();
  let done = false;
  const finish = async (save) => {
    if (done) return;
    done = true;
    const name = field.value;
    if (save && name !== s.name) {
      const ok = await run({ action: "rename", id: s.id, name });
      if (!ok) {
        // Invalid name: the message is in the status bar, the old name stays.
        render();
      }
    } else {
      render();
      focusGrid();
    }
  };
  field.addEventListener("keydown", (e) => {
    e.stopPropagation();
    if (e.key === "Enter") finish(true);
    else if (e.key === "Escape") finish(false);
  });
  field.addEventListener("input", () => (field.size = Math.max(4, field.value.length + 1)));
  field.addEventListener("blur", () => finish(true));
}

/** Move or Copy dialog: position, and whether to copy. */
async function moveOrCopy(s) {
  const { sheets } = getSheets();
  const choices = sheets
    .filter((x) => x.id !== s.id)
    .map((x) => ({ value: String(sheets.indexOf(x)), label: x.name }));
  choices.push({ value: "end", label: t("sheet.move.end") });
  const r = await ask({
    title: t("sheet.move.title", { name: s.name }),
    text: t("sheet.move.before"),
    choices,
    buttons: [
      { id: "cancel", label: t("btn.cancel") },
      { id: "copy", label: t("sheet.move.copy") },
      { id: "move", label: t("sheet.move.move"), primary: true },
    ],
  });
  if (r.button === "cancel" || r.choice == null) return focusGrid();
  const from = sheets.indexOf(s);
  let to = r.choice === "end" ? sheets.length : Number(r.choice);
  if (r.button === "copy") return run({ action: "copy", id: s.id, to });
  // Moving: positions after the sheet shift by one once it is taken out
  if (to > from) to -= 1;
  run({ action: "move", id: s.id, to });
}

async function unhide() {
  const hidden = getSheets().sheets.filter((s) => s.state === "hidden");
  if (!hidden.length) return;
  const r = await ask({
    title: t("sheet.unhide.title"),
    text: t("sheet.unhide.text"),
    choices: hidden.map((s) => ({ value: String(s.id), label: s.name })),
    buttons: [
      { id: "cancel", label: t("btn.cancel") },
      { id: "ok", label: t("sheet.menu.unhide.ok"), primary: true },
    ],
  });
  if (r.button === "ok" && r.choice) run({ action: "hide", id: Number(r.choice), hidden: false });
  else focusGrid();
}

function contextMenu(s, at) {
  const { sheets } = getSheets();
  popover(at, (pop) => {
    pop.classList.add("border-pop");
    const item = (label, fn, { key = "", disabled = false } = {}) => {
      const x = document.createElement("button");
      x.className = "menu-item";
      x.disabled = disabled;
      x.innerHTML = `<span>${label}</span>${key ? `<kbd>${key}</kbd>` : ""}`;
      x.addEventListener("click", () => {
        closePop();
        fn();
      });
      pop.append(x);
    };
    const lastVisible = sheets.filter(visible).length === 1;
    item(t("sheet.menu.insert"), () => addSheet(true), { key: t("sheet.menu.insert.key") });
    item(t("sheet.menu.delete"), () => deleteSheet(s), { disabled: lastVisible });
    item(t("sheet.menu.rename"), () => rename(s));
    item(t("sheet.menu.move"), () => moveOrCopy(s));
    item(t("sheet.menu.color"), () => colorMenu(s, at));
    item(t("sheet.menu.hide"), () => run({ action: "hide", id: s.id, hidden: true }), { disabled: lastVisible });
    item(t("sheet.menu.unhide"), unhide, { disabled: !sheets.some((x) => x.state === "hidden") });
  });
}

function colorMenu(s, at) {
  popover(at, (pop) =>
    palette(pop, {
      autoLabel: t("sheet.menu.nocolor"),
      onPick: (hex) => run({ action: "color", id: s.id, color: hex }),
    }),
  );
}

/** A list of every visible sheet, to jump to one (many tabs). */
function listMenu(anchor) {
  const { sheets, active } = getSheets();
  popover(anchor, (pop) => {
    pop.classList.add("combo-pop");
    for (const s of sheets.filter(visible)) {
      const x = document.createElement("button");
      x.className = "menu-item";
      x.textContent = s.name;
      if (s.id === active) x.setAttribute("aria-current", "true");
      x.addEventListener("click", () => {
        closePop();
        activate(s.id);
      });
      pop.append(x);
    }
  });
}

/* ---------- dragging tabs (move; with Ctrl, copy) ---------- */

let drag = null; // {s, x, started, marker, target}

function onPointerDown(e, s) {
  if (e.button !== 0) return;
  drag = { s, x: e.clientX, started: false, marker: null, target: null };
}

function onPointerMove(e) {
  if (!drag) return;
  if (!drag.started) {
    if (Math.abs(e.clientX - drag.x) < 6) return;
    drag.started = true;
    drag.marker = document.createElement("span");
    drag.marker.className = "sheet-drop";
    bar.append(drag.marker);
    document.body.classList.add("dragging-tab");
  }
  // The gap the pointer is nearest to: before the first tab whose middle is to its right
  const tabs = [...bar.querySelectorAll(".sheet-tab[data-id]")];
  let target = tabs.find((el) => {
    const r = el.getBoundingClientRect();
    return e.clientX < r.left + r.width / 2;
  });
  const { sheets } = getSheets();
  drag.target = target ? sheets.findIndex((x) => x.id === Number(target.dataset.id)) : sheets.length;
  const base = bar.getBoundingClientRect();
  const edge = target ? target.getBoundingClientRect().left : tabs.at(-1).getBoundingClientRect().right;
  drag.marker.style.left = `${edge - base.left + bar.scrollLeft - 2}px`;
  drag.marker.classList.toggle("copy", e.ctrlKey);
}

function onPointerUp(e) {
  if (!drag) return;
  const d = drag;
  drag = null;
  document.body.classList.remove("dragging-tab");
  d.marker?.remove();
  if (!d.started || d.target == null) return;
  const { sheets } = getSheets();
  const from = sheets.findIndex((x) => x.id === d.s.id);
  if (e.ctrlKey) {
    log.debug(`tab ${d.s.name} copied to position ${d.target}`);
    run({ action: "copy", id: d.s.id, to: d.target });
  } else {
    const to = d.target > from ? d.target - 1 : d.target;
    if (to === from) return;
    log.debug(`tab ${d.s.name} moved to position ${to}`);
    run({ action: "move", id: d.s.id, to });
  }
}

/* ---------- drawing ---------- */

function render() {
  const { sheets, active } = getSheets();
  bar.replaceChildren();
  const list = document.createElement("button");
  list.className = "sheet-nav";
  list.title = t("sheet.list.tip");
  list.textContent = "☰";
  list.addEventListener("mousedown", (e) => e.preventDefault());
  list.addEventListener("click", () => listMenu(list));
  bar.append(list);
  for (const s of sheets.filter(visible)) {
    const tab = document.createElement("span");
    tab.className = "sheet-tab";
    tab.dataset.id = s.id;
    tab.textContent = s.name;
    tab.title = s.name;
    if (s.id === active) tab.classList.add("active");
    if (s.color) {
      tab.classList.add("colored");
      tab.style.setProperty("--tab-color", `#${s.color}`);
      tab.style.setProperty("--tab-fill", `#${tint(s.color, 0.5)}`);
    }
    tab.addEventListener("mousedown", (e) => {
      if (e.target.tagName === "INPUT") return;
      e.preventDefault();
      if (e.button === 0 && s.id !== active) activate(s.id);
      onPointerDown(e, s);
    });
    tab.addEventListener("dblclick", () => rename(s));
    tab.addEventListener("contextmenu", (e) => {
      e.preventDefault();
      if (s.id !== active) activate(s.id);
      contextMenu(s, { x: e.clientX, y: e.clientY });
    });
    bar.append(tab);
  }
  const add = document.createElement("button");
  add.className = "sheet-tab add";
  add.textContent = "+";
  add.title = t("sheet.add.tip");
  add.addEventListener("mousedown", (e) => e.preventDefault());
  add.addEventListener("click", () => addSheet(false));
  bar.append(add);
  bar.querySelector(".sheet-tab.active")?.scrollIntoView({ block: "nearest", inline: "nearest" });
}

function onKey(e) {
  if (document.querySelector(".overlay")) return;
  if (e.ctrlKey && !e.altKey && !e.shiftKey && (e.key === "PageDown" || e.key === "PageUp")) {
    e.preventDefault();
    e.stopPropagation();
    if (isEditing()) commitPending().then((ok) => ok && step(e.key === "PageDown" ? 1 : -1));
    else step(e.key === "PageDown" ? 1 : -1);
  } else if (e.key === "F11" && e.shiftKey && !e.ctrlKey && !e.altKey) {
    e.preventDefault();
    e.stopPropagation();
    addSheet(true);
  }
}

export function initSheets(statusFn) {
  setStatus = statusFn;
  bar = document.getElementById("sheet-tabs");
  onSheets(render);
  render();
  document.addEventListener("keydown", onKey, true);
  window.addEventListener("pointermove", onPointerMove);
  window.addEventListener("pointerup", onPointerUp);
  log.info("sheet tabs ready", { sheets: getSheets().sheets.length, current: current()?.name });
}
