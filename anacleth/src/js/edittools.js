// Anacleth Table: editing tools (stage 6b). The fill handle and Fill Down/Right/Up/Left
// (GRD-CEL-008, 010), Clear (GRD-CEL-019), Go To and the Name Box (GRD-CEL-007), and zoom
// (GRD-UI-006: status bar, View › Zoom, Ctrl+wheel).
import { backend } from "./bridge.js";
import { ask } from "./dialog.js";
import { markEdited } from "./files.js";
import { closePop, popover } from "./format.js";
import { t } from "./i18n.js";
import { logger } from "./log.js";
import { activate } from "./sheets.js";
import { findMenuItems, sortFilterMenuButton } from "./data.js";
import {
  applyUpdate, applyZoom, cellAtPoint, commitPending, getRange, getSheets, getZoom, isEditing, mergeAt, onRender, rangeBox,
  onDims, onSelectionChange, onZoom, selectRange,
} from "./table.js";

const log = logger("edittools");
let setStatus = () => {};
const $ = (id) => document.getElementById(id);
const wrap = () => document.querySelector(".grid-wrap");
const focusGrid = () => wrap()?.focus();
const corners = (g) => [g.r1, g.c1, g.r2, g.c2];
const same = (a, b) => a.r1 === b.r1 && a.c1 === b.c1 && a.r2 === b.r2 && a.c2 === b.c2;

function message(code, prefix) {
  const msg = t(`${prefix}.${code}`);
  setStatus(msg === `${prefix}.${code}` ? String(code) : msg, true);
}

/* ---------- fill (GRD-CEL-008, 010) ---------- */

async function fill(src, target, mode) {
  if (!(await commitPending())) return;
  try {
    const r = await backend.tableFill(corners(src), target ? corners(target) : null, mode);
    applyUpdate(r.update);
    selectRange(...r.range, false);
    markEdited();
    setStatus(null);
  } catch (e) {
    const code = String(e);
    if (code !== "NOTHING" && code !== "BAD") message(code, "fill.err");
  }
  focusGrid();
}

/** Fill Down/Right/Up/Left: the first (last) row or column copied over the selection; a
 *  single row (column) takes the one before it, as Ctrl+D does on one cell. */
function fillDirection(dir) {
  const g = getRange();
  const vertical = dir === "down" || dir === "up";
  let src;
  let target = g;
  if (vertical && g.r1 === g.r2) {
    if (dir !== "down" || g.r1 === 0) return;
    src = { ...g, r1: g.r1 - 1, r2: g.r1 - 1 };
    target = { ...g, r1: g.r1 - 1 };
  } else if (!vertical && g.c1 === g.c2) {
    if (dir !== "right" || g.c1 === 0) return;
    src = { ...g, c1: g.c1 - 1, c2: g.c1 - 1 };
    target = { ...g, c1: g.c1 - 1 };
  } else if (dir === "down") src = { ...g, r2: g.r1 };
  else if (dir === "up") src = { ...g, r1: g.r2 };
  else if (dir === "right") src = { ...g, c2: g.c1 };
  else src = { ...g, c1: g.c2 };
  log.debug(`fill ${dir}`);
  fill(src, target, "copy");
}

// The small square at the bottom-right corner of the selection
let handle = null;
let preview = null;

function placeHandle() {
  if (!handle) return;
  const g = getRange();
  const m = mergeAt(g.r2, g.c2);
  if (isEditing()) {
    handle.style.display = "none";
    return;
  }
  const box = m ? rangeBox(m[0], m[1], m[2], m[3]) : rangeBox(g.r2, g.c2, g.r2, g.c2);
  handle.style.display = "";
  handle.style.left = `${box.left + box.width - 4}px`;
  handle.style.top = `${box.top + box.height - 4}px`;
}

/** The block the handle reaches when dragged to cell (r, c): the source extended in the
 *  direction it is dragged furthest. */
function reach(src, r, c) {
  const down = r - src.r2;
  const up = src.r1 - r;
  const right = c - src.c2;
  const left = src.c1 - c;
  const vert = Math.max(down, up);
  const horz = Math.max(right, left);
  if (vert <= 0 && horz <= 0) return src;
  if (vert >= horz) return down > 0 ? { ...src, r2: r } : { ...src, r1: r };
  return right > 0 ? { ...src, c2: c } : { ...src, c1: c };
}

function startHandleDrag(e) {
  if (e.button !== 0 || isEditing()) return;
  e.preventDefault();
  e.stopPropagation();
  const src = getRange();
  let target = src;
  preview = document.createElement("div");
  preview.className = "fill-preview";
  wrap().append(preview);
  const move = (ev) => {
    const w = wrap();
    const base = w.getBoundingClientRect();
    const p = cellAtPoint(ev.clientX - base.left + w.scrollLeft, ev.clientY - base.top + w.scrollTop);
    target = reach(src, p.r, p.c);
    const b = rangeBox(target.r1, target.c1, target.r2, target.c2);
    Object.assign(preview.style, { left: `${b.left}px`, top: `${b.top}px`, width: `${b.width}px`, height: `${b.height}px` });
  };
  const up = (ev) => {
    window.removeEventListener("mousemove", move);
    window.removeEventListener("mouseup", up, true);
    preview?.remove();
    preview = null;
    if (same(src, target)) return;
    // Ctrl switches: one cell becomes a series, a series becomes a copy (as in the reference)
    const single = src.r1 === src.r2 && src.c1 === src.c2;
    const mode = ev.ctrlKey ? (single ? "series" : "copy") : "auto";
    log.debug(`fill handle ${mode}`);
    fill(src, target, mode);
  };
  window.addEventListener("mousemove", move);
  window.addEventListener("mouseup", up, true);
  move(e);
}

/* ---------- clear (GRD-CEL-019) ---------- */

async function clear(what) {
  if (!(await commitPending())) return;
  const g = getRange();
  try {
    applyUpdate(await backend.tableClearParts(g, what));
    selectRange(...corners(g), false);
    markEdited();
  } catch (e) {
    setStatus(String(e), true);
  }
  focusGrid();
}

/* ---------- Go To and the Name Box (GRD-CEL-007) ---------- */

async function goTo(text, define = false) {
  if (!text.trim()) return false;
  try {
    const r = await backend.tableGoto(text, define ? corners(getRange()) : null);
    if (r.sheet !== getSheets().active) await activate(r.sheet);
    selectRange(...r.range);
    setStatus(null);
    focusGrid();
    return true;
  } catch (e) {
    const code = String(e);
    message(code, code.startsWith("NAME_") ? "names.err" : "goto.err");
    return false;
  }
}

async function goToDialog() {
  if (!(await commitPending())) return;
  const r = await ask({
    title: t("goto.title"),
    input: { label: t("goto.label"), value: $("name-box").value },
    buttons: [
      { id: "cancel", label: t("btn.cancel") },
      { id: "ok", label: t("btn.ok"), primary: true },
    ],
  });
  if (r.button === "ok") await goTo(r.value ?? "");
  else focusGrid();
}

function initNameBox() {
  const box = $("name-box");
  box.readOnly = false;
  box.title = t("goto.namebox.tip");
  box.addEventListener("focus", () => box.select());
  box.addEventListener("keydown", async (e) => {
    e.stopPropagation();
    if (e.key === "Enter") {
      e.preventDefault();
      // A new name typed here names the selection (GRD-FX-014)
      if (!(await goTo(box.value, true))) box.select();
    } else if (e.key === "Escape") {
      e.preventDefault();
      const g = getRange();
      selectRange(...corners(g), false);
      focusGrid();
    }
  });
}

/* ---------- zoom (GRD-UI-006) ---------- */

let saveTimer = null;
const zoomCtl = {};

function setZoom(percent) {
  const p = Math.max(10, Math.min(400, Math.round(percent)));
  applyZoom(p);
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => backend.tableZoom(p).catch(() => {}), 300);
}

function showZoom(z) {
  const p = Math.round(z * 100);
  if (zoomCtl.slider) zoomCtl.slider.value = String(p);
  if (zoomCtl.label) zoomCtl.label.textContent = `${p}%`;
  placeHandle();
}

async function zoomDialog() {
  const r = await ask({
    title: t("zoom.title"),
    choices: ["200", "100", "75", "50", "25", "custom"].map((v) => ({ value: v, label: v === "custom" ? t("zoom.custom") : `${v}%` })),
    input: { label: t("zoom.custom.label"), value: String(Math.round(getZoom() * 100)) },
    buttons: [
      { id: "cancel", label: t("btn.cancel") },
      { id: "ok", label: t("btn.ok"), primary: true },
    ],
  });
  if (r.button !== "ok") return focusGrid();
  const n = r.choice === "custom" ? parseInt(r.value ?? "", 10) : Number(r.choice);
  if (Number.isFinite(n) && n >= 10 && n <= 400) setZoom(n);
  else setStatus(t("zoom.bad"), true);
  focusGrid();
}

/** Zoom so that the selection fills the visible grid. */
function zoomToSelection() {
  const g = getRange();
  const z = getZoom();
  const box = rangeBox(g.r1, g.c1, g.r2, g.c2);
  const w = box.width / z;
  const h = box.height / z;
  const area = wrap();
  // Room for the headers (shown at the same zoom)
  const fit = Math.min((area.clientWidth - 50 * z) / w, (area.clientHeight - 30 * z) / h);
  setZoom(Math.floor(fit * 100));
  selectRange(...corners(g));
}

function statusZoom() {
  const box = document.createElement("span");
  box.className = "zoom-ctl";
  const btn = (text, title, fn) => {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = text;
    b.title = title;
    b.addEventListener("click", fn);
    return b;
  };
  const slider = Object.assign(document.createElement("input"), { type: "range", min: "10", max: "400", step: "5", value: "100", title: t("zoom.slider") });
  slider.addEventListener("input", () => setZoom(Number(slider.value)));
  const label = btn("100%", t("zoom.title"), zoomDialog);
  label.className = "zoom-pct";
  const step = (d) => () => setZoom(Math.round((getZoom() * 100 + d) / 10) * 10);
  box.append(btn("−", t("zoom.out"), step(-10)), slider, btn("+", t("zoom.in"), step(10)), label);
  zoomCtl.slider = slider;
  zoomCtl.label = label;
  return box;
}

/** View › Zoom. */
export function zoomGroup() {
  const g = document.createElement("div");
  g.className = "group";
  const cmds = document.createElement("div");
  cmds.className = "cmds";
  const cmd = (icon, label, fn) => {
    const b = document.createElement("button");
    b.className = "cmd";
    b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${icon}</svg><span></span>`;
    b.querySelector("span").textContent = label;
    b.addEventListener("mousedown", (e) => e.preventDefault());
    b.addEventListener("click", fn);
    return b;
  };
  cmds.append(
    cmd('<circle cx="10.5" cy="10.5" r="6"/><path d="m15 15 5 5M8 10.5h5M10.5 8v5"/>', t("zoom.cmd"), zoomDialog),
    cmd('<rect x="4" y="4" width="16" height="16" rx="2"/><path d="M8 15V9l2 2 2-2v6M15 9v6"/>', "100%", () => setZoom(100)),
    cmd('<rect x="3" y="5" width="18" height="14" rx="1.5" stroke-dasharray="2 2"/><rect x="8" y="9" width="8" height="6"/>', t("zoom.selection"), zoomToSelection),
  );
  g.append(cmds);
  g.insertAdjacentHTML("beforeend", `<span class="label">${t("group.zoom")}</span>`);
  return g;
}

/* ---------- Home › Editing ---------- */

function item(pop, label, fn, key = "") {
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

const ICONS = {
  fill: '<path d="M12 4v12m-5-5 5 5 5-5"/><path d="M5 20h14"/>',
  clear: '<path d="m7 17 9-9 4 4-6 6H9z"/><path d="M4 20h16"/>',
  find: '<circle cx="10.5" cy="10.5" r="6"/><path d="m15 15 5 5"/>',
};

/** Home › Editing: Fill and Clear stacked, Sort & Filter, Find & Select. */
export function editingGroup() {
  const g = document.createElement("div");
  g.className = "group";
  const cmds = document.createElement("div");
  cmds.className = "cmds";
  const stack = document.createElement("div");
  stack.className = "stack";
  const menu = (key, build) => {
    const b = document.createElement("button");
    b.className = "cmd";
    b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${ICONS[key]}</svg><span></span>`;
    b.querySelector("span").textContent = t(`editing.${key}`);
    b.addEventListener("mousedown", (e) => e.preventDefault());
    b.addEventListener("click", () =>
      popover(b, (pop) => {
        pop.classList.add("border-pop");
        build(pop);
      }),
    );
    return b;
  };
  stack.append(
    menu("fill", (pop) => {
      item(pop, t("fill.down"), () => fillDirection("down"), "Ctrl+D");
      item(pop, t("fill.right"), () => fillDirection("right"), "Ctrl+R");
      item(pop, t("fill.up"), () => fillDirection("up"));
      item(pop, t("fill.left"), () => fillDirection("left"));
    }),
    menu("clear", (pop) => {
      item(pop, t("clear.all"), () => clear("all"));
      item(pop, t("clear.formats"), () => clear("formats"));
      item(pop, t("clear.contents"), () => clear("contents"), t("key.delete"));
    }),
  );
  const stack2 = document.createElement("div");
  stack2.className = "stack";
  stack2.append(
    sortFilterMenuButton(),
    menu("find", (pop) => {
      findMenuItems(pop);
      pop.append(Object.assign(document.createElement("div"), { className: "menu-sep" }));
      item(pop, t("goto.menu"), goToDialog, "F5");
    }),
  );
  for (const b of [...stack.children, ...stack2.children]) b.classList.add("small");
  cmds.append(stack, stack2);
  g.append(cmds);
  g.insertAdjacentHTML("beforeend", `<span class="label">${t("group.editing")}</span>`);
  return g;
}

/* ---------- keys ---------- */

function onKey(e) {
  if (document.querySelector(".overlay")) return;
  const focus = document.activeElement;
  if (isEditing() || focus?.closest?.("input, textarea, select, [contenteditable=true]")) return;
  const plain = !e.ctrlKey && !e.altKey && !e.metaKey && !e.shiftKey;
  let action = null;
  if ((plain && e.key === "F5") || (e.ctrlKey && !e.shiftKey && !e.altKey && e.code === "KeyG")) action = goToDialog;
  else if (e.ctrlKey && !e.shiftKey && !e.altKey && e.code === "KeyD") action = () => fillDirection("down");
  else if (e.ctrlKey && !e.shiftKey && !e.altKey && e.code === "KeyR") action = () => fillDirection("right");
  if (!action) return;
  e.preventDefault();
  e.stopPropagation();
  action();
}

export function initEditTools(statusFn) {
  setStatus = statusFn;
  handle = document.createElement("div");
  handle.className = "fill-handle";
  handle.title = t("fill.handle.tip");
  handle.addEventListener("mousedown", startHandleDrag);
  handle.addEventListener("dblclick", (e) => {
    e.preventDefault();
    fill(getRange(), null, "auto");
  });
  wrap().append(handle);
  onSelectionChange(placeHandle);
  onDims(placeHandle);
  onRender(placeHandle);
  onZoom(showZoom);
  window.addEventListener("resize", placeHandle);
  document.addEventListener("keydown", onKey, true);
  initNameBox();
  $("status-right")?.before(statusZoom());
  wrap().addEventListener(
    "wheel",
    (e) => {
      if (!e.ctrlKey) return;
      e.preventDefault();
      setZoom(Math.round((getZoom() * 100 + (e.deltaY < 0 ? 10 : -10)) / 10) * 10);
    },
    { passive: false },
  );
  // Hidden while a cell is being typed in; back when the editing ends
  document.addEventListener("focusin", placeHandle);
  placeHandle();
}
