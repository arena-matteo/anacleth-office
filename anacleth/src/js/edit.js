// Anacleth Table: undo/redo (XCT-UND-001) and cut/copy/paste (GRD-CEL-014, XCT-CLP-001).
// The core keeps the history and does the work; this module has the buttons (Clipboard
// group, Undo/Redo in the title band), the shortcuts and the dashed outline of copied cells.
import { backend } from "./bridge.js";
import { ask } from "./dialog.js";
import { markEdited } from "./files.js";
import { t } from "./i18n.js";
import { logger } from "./log.js";
import { closePop, popover } from "./format.js";
import { applyUpdate, getRange, hasMarquee, isEditing, onHistory, onSelectionEnd, selectRange, setMarquee } from "./table.js";

const log = logger("edit");
let setStatus = () => {};
let history = { undo: null, redo: null };
const qat = { undo: null, redo: null };

const ICONS = {
  paste: '<path d="M8 4h8v3H8z"/><path d="M8 5.5H5.5v15h13v-15H16"/><path d="M9 12h6M9 15.5h6"/>',
  cut: '<circle cx="7" cy="17" r="3"/><circle cx="17" cy="17" r="3"/><path d="M9 15 18 3M15 15 6 3"/>',
  copy: '<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V5a1 1 0 0 0-1-1H5a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h3"/>',
  undo: '<path d="M9 14 4 9l5-5"/><path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11"/>',
  redo: '<path d="m15 14 5-5-5-5"/><path d="M20 9H9.5a5.5 5.5 0 0 0 0 11H13"/>',
  painter: '<rect x="4" y="3" width="14" height="6" rx="1.5"/><path d="M18 6h2v5h-8v3"/><rect x="10.5" y="14" width="3" height="7" rx="1"/>',
  arrow: '<path d="m7 10 5 5 5-5"/>',
};
const icon = (name) => `<svg viewBox="0 0 24 24" aria-hidden="true">${ICONS[name]}</svg>`;

const focusGrid = () => document.querySelector(".grid-wrap")?.focus();

/* ---------- undo / redo ---------- */

function describe(label) {
  return label ? t(`undo.${label}`) : null;
}

function showHistory(h) {
  history = h;
  for (const kind of ["undo", "redo"]) {
    const b = qat[kind];
    if (!b) continue;
    const what = describe(h[kind]);
    b.disabled = !what;
    const key = kind === "undo" ? "Ctrl+Z" : "Ctrl+Y";
    b.title = what ? `${t(`edit.${kind}`)}: ${what} (${key})` : `${t(`edit.${kind}`)} (${key})`;
  }
}

async function undo(redo = false) {
  if (!(redo ? history.redo : history.undo)) return;
  try {
    const r = await backend.tableUndo(redo);
    applyUpdate(r.update);
    selectRange(...r.range);
    markEdited();
    setStatus(t(redo ? "status.redone" : "status.undone", { what: describe(r.label) }));
  } catch (e) {
    if (String(e) !== "NOTHING") log.warn(`undo failed: ${e}`);
  }
  focusGrid();
}

/* ---------- clipboard ---------- */

export async function copy(cut = false) {
  const g = getRange();
  try {
    await backend.tableCopy(g, cut);
    setMarquee(g);
    setStatus(t(cut ? "status.cut" : "status.copied"));
  } catch (e) {
    setStatus(t("status.clipboard.error", { msg: String(e) }), true);
  }
  focusGrid();
}

/** Paste (options null) or Paste Special (GRD-CEL-015) onto the selection. */
export async function paste(options = null) {
  const g = getRange();
  let confirmLarge = false;
  for (;;) {
    try {
      const r = options ? await backend.tablePasteSpecial(g, options, confirmLarge) : await backend.tablePaste(g, confirmLarge);
      applyUpdate(r.update);
      selectRange(...r.range);
      if (r.cutDone) setMarquee(null);
      markEdited();
      setStatus(null);
      break;
    } catch (e) {
      const msg = String(e);
      if (msg.startsWith("LARGE:") && !confirmLarge) {
        const { button } = await ask({
          title: t("dlg.paste.large.title"),
          text: t("dlg.paste.large.text", { mb: msg.slice(6) }),
          buttons: [
            { id: "cancel", label: t("btn.cancel") },
            { id: "ok", label: t("btn.paste"), primary: true },
          ],
        });
        log.info(`large paste: user chose ${button}`);
        if (button !== "ok") break;
        confirmLarge = true;
        continue;
      }
      if (msg === "EMPTY") setStatus(t("status.paste.empty"));
      else if (msg === "OUT_OF_SHEET") setStatus(t("status.paste.outside"), true);
      else if (msg === "CUT") setStatus(t("status.paste.cut"), true);
      else setStatus(t("status.clipboard.error", { msg }), true);
      break;
    }
  }
  focusGrid();
}

const special = (what, extra = {}) => paste({ what, op: "none", skipBlanks: false, transpose: false, link: false, ...extra });

/* ---------- Paste Special dialog ---------- */

const WHAT = ["all", "formulas", "values", "formats", "all_except_borders", "column_widths", "formulas_and_number_formats", "values_and_number_formats"];
const OPS = ["none", "add", "subtract", "multiply", "divide"];

function radios(name, values, labelOf) {
  const box = document.createElement("fieldset");
  box.className = "choices";
  values.forEach((v, i) => {
    const l = document.createElement("label");
    l.innerHTML = `<input type="radio" name="${name}" value="${v}"${i === 0 ? " checked" : ""}>`;
    l.append(labelOf(v));
    box.append(l);
  });
  return box;
}

function check(label) {
  const l = document.createElement("label");
  l.className = "check";
  l.innerHTML = `<input type="checkbox">`;
  l.append(label);
  return l;
}

/** The Paste Special dialog: resolves with the options, or null when cancelled. */
function pasteSpecialDialog() {
  return new Promise((resolve) => {
    const overlay = document.createElement("div");
    overlay.className = "overlay";
    const box = document.createElement("section");
    box.className = "card dialog paste-dialog";
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-modal", "true");
    box.innerHTML = `<h2>${t("paste.dlg.title")}</h2>`;
    const cols = document.createElement("div");
    cols.className = "paste-cols";
    const what = radios("ps-what", WHAT, (v) => t(`paste.${v}`));
    what.insertAdjacentHTML("afterbegin", `<legend>${t("paste.dlg.what")}</legend>`);
    const op = radios("ps-op", OPS, (v) => t(`paste.op.${v}`));
    op.insertAdjacentHTML("afterbegin", `<legend>${t("paste.dlg.op")}</legend>`);
    cols.append(what, op);
    const skip = check(t("paste.skip_blanks"));
    const transpose = check(t("paste.transpose"));
    const checks = document.createElement("div");
    checks.className = "paste-checks";
    checks.append(skip, transpose);
    box.append(cols, checks);
    const options = (link) => ({
      what: box.querySelector("input[name=ps-what]:checked").value,
      op: box.querySelector("input[name=ps-op]:checked").value,
      skipBlanks: skip.firstChild.checked,
      transpose: transpose.firstChild.checked,
      link,
    });
    // Operations only combine content; Paste Link ignores every other choice.
    const sync = () => {
      const w = box.querySelector("input[name=ps-what]:checked").value;
      const noContent = w === "formats" || w === "column_widths";
      op.disabled = noContent;
      skip.firstChild.disabled = w === "column_widths";
      transpose.firstChild.disabled = w === "column_widths";
    };
    what.addEventListener("change", sync);
    const row = document.createElement("div");
    row.className = "row";
    const previous = document.activeElement;
    const done = (result) => {
      overlay.remove();
      document.removeEventListener("keydown", onKey, true);
      previous?.focus?.();
      resolve(result);
    };
    const button = (label, cls, fn) => {
      const b = document.createElement("button");
      b.textContent = label;
      if (cls) b.className = cls;
      b.addEventListener("click", fn);
      return b;
    };
    const ok = button(t("btn.ok"), "primary", () => done(options(false)));
    row.append(
      button(t("paste.link"), "", () => done(options(true))),
      Object.assign(document.createElement("span"), { className: "spacer" }),
      button(t("btn.cancel"), "", () => done(null)),
      ok,
    );
    box.append(row);
    const onKey = (e) => {
      if (e.key === "Escape") {
        e.preventDefault();
        e.stopPropagation();
        done(null);
      } else if (e.key === "Enter") {
        e.preventDefault();
        e.stopPropagation();
        done(options(false));
      } else {
        e.stopPropagation();
      }
    };
    overlay.append(box);
    overlay.addEventListener("mousedown", (e) => {
      if (e.target === overlay) done(null);
    });
    document.addEventListener("keydown", onKey, true);
    document.body.append(overlay);
    ok.focus();
  });
}

async function openPasteSpecial() {
  const options = await pasteSpecialDialog();
  log.info(`paste special dialog: ${options ? JSON.stringify(options) : "cancelled"}`);
  if (options) await paste(options);
  else focusGrid();
}

function pasteMenu(anchor) {
  popover(anchor, (pop) => {
    pop.classList.add("border-pop");
    const item = (label, fn, key = "") => {
      const x = document.createElement("button");
      x.className = "menu-item";
      x.innerHTML = `<span>${label}</span>${key ? `<kbd>${key}</kbd>` : ""}`;
      x.addEventListener("mousedown", (e) => e.preventDefault());
      x.addEventListener("click", () => {
        closePop();
        fn();
      });
      pop.append(x);
    };
    const head = (label) => pop.append(Object.assign(document.createElement("div"), { className: "pal-label", textContent: label }));
    head(t("paste.head.paste"));
    item(t("paste.all"), () => paste(), "Ctrl+V");
    item(t("paste.formulas"), () => special("formulas"));
    item(t("paste.formulas_and_number_formats"), () => special("formulas_and_number_formats"));
    item(t("paste.all_except_borders"), () => special("all_except_borders"));
    item(t("paste.transpose"), () => special("all", { transpose: true }));
    head(t("paste.head.values"));
    item(t("paste.values"), () => special("values"));
    item(t("paste.values_and_number_formats"), () => special("values_and_number_formats"));
    head(t("paste.head.other"));
    item(t("paste.formats"), () => special("formats"));
    item(t("paste.column_widths"), () => special("column_widths"));
    item(t("paste.link"), () => special("all", { link: true }));
    item(t("paste.special"), openPasteSpecial, "Ctrl+Alt+V");
  });
}

/* ---------- Format Painter (GRD-FMT-013) ---------- */

let painter = null; // null, or { sticky }
let painterBtn = null;

function stopPainter() {
  if (!painter) return;
  painter = null;
  document.body.classList.remove("painting");
  painterBtn?.setAttribute("aria-pressed", "false");
  setStatus(null);
  log.debug("format painter off");
}

async function startPainter(sticky) {
  if (!painter) {
    await backend.tablePainterPick(getRange());
    setMarquee(null);
  }
  painter = { sticky };
  document.body.classList.add("painting");
  painterBtn?.setAttribute("aria-pressed", "true");
  setStatus(t(sticky ? "status.painter.sticky" : "status.painter.once"));
  log.debug(`format painter on (${sticky ? "sticky" : "once"})`);
  focusGrid();
}

async function paintSelection(g) {
  if (!painter) return;
  const sticky = painter.sticky;
  if (!sticky) stopPainter();
  try {
    const r = await backend.tablePainterApply(g);
    applyUpdate(r.update);
    selectRange(...r.range, false);
    markEdited();
  } catch (e) {
    setStatus(t("status.clipboard.error", { msg: String(e) }), true);
  }
}

function cancelMarquee() {
  setMarquee(null);
  backend.tableClipCancel().catch(() => {});
  setStatus(null);
}

/* ---------- buttons and shortcuts ---------- */

function cmd(name, label, tip, onClick) {
  const b = document.createElement("button");
  b.className = "cmd";
  b.innerHTML = `${icon(name)}<span>${label}</span>`;
  b.title = tip;
  b.addEventListener("click", onClick);
  return b;
}

/** The Clipboard group for the Home tab. */
export function clipboardGroup() {
  const g = document.createElement("div");
  g.className = "group clipgroup";
  const cmds = document.createElement("div");
  cmds.className = "cmds";
  const pasteBox = document.createElement("span");
  pasteBox.className = "paste-split";
  const arrow = document.createElement("button");
  arrow.className = "paste-arrow";
  arrow.innerHTML = icon("arrow");
  arrow.title = t("edit.paste.menu");
  arrow.addEventListener("mousedown", (e) => e.preventDefault());
  arrow.addEventListener("click", () => pasteMenu(pasteBox));
  pasteBox.append(cmd("paste", t("edit.paste"), `${t("edit.paste")} (Ctrl+V)`, () => paste()), arrow);
  painterBtn = cmd("painter", t("painter"), t("painter.tip"), (e) => {
    // Second click of a double click: keep it on; a single click on an active painter stops it.
    if (e.detail === 2) startPainter(true);
    else if (painter) stopPainter();
    else startPainter(false);
  });
  painterBtn.setAttribute("aria-pressed", "false");
  painterBtn.addEventListener("mousedown", (e) => e.preventDefault());
  // Paste large; Cut, Copy and Format Painter small, stacked beside it
  const stack = document.createElement("div");
  stack.className = "stack";
  stack.append(
    cmd("cut", t("edit.cut"), `${t("edit.cut")} (Ctrl+X)`, () => copy(true)),
    cmd("copy", t("edit.copy"), `${t("edit.copy")} (Ctrl+C)`, () => copy(false)),
    painterBtn,
  );
  for (const b of stack.children) b.classList.add("small");
  cmds.append(pasteBox, stack);
  g.append(cmds);
  g.insertAdjacentHTML("beforeend", `<span class="label">${t("group.clipboard")}</span>`);
  return g;
}

/** Undo and Redo in the title band (the quick access place, as in the reference). */
function buildQat() {
  const band = document.querySelector(".band");
  const box = document.createElement("span");
  box.className = "qat";
  for (const kind of ["undo", "redo"]) {
    const b = document.createElement("button");
    b.className = "qat-btn";
    b.innerHTML = icon(kind);
    b.setAttribute("aria-label", t(`edit.${kind}`));
    b.addEventListener("click", () => undo(kind === "redo"));
    qat[kind] = b;
    box.append(b);
  }
  band.append(box);
  showHistory(history);
}

/** Ctrl+Z / Ctrl+Y (and Ctrl+Shift+Z) / Ctrl+X / Ctrl+C / Ctrl+V, Esc for the outline.
 *  Physical keys, so they work on any layout. While a cell is being typed in, the text
 *  field keeps its own editing shortcuts. */
function onShortcut(e) {
  if (document.querySelector(".overlay")) return;
  const focus = document.activeElement;
  const typing = isEditing() || focus?.classList.contains("cell-editor") || focus?.id === "formula";
  if (typing) return;
  if (e.key === "Escape" && painter) {
    e.preventDefault();
    stopPainter();
    return;
  }
  if (e.code === "KeyV" && (e.ctrlKey || e.metaKey) && e.altKey && !e.shiftKey) {
    e.preventDefault();
    e.stopPropagation();
    openPasteSpecial();
    return;
  }
  if (e.key === "Escape" && hasMarquee()) {
    e.preventDefault();
    cancelMarquee();
    return;
  }
  if (e.key === "Enter" && hasMarquee() && !e.shiftKey && !e.ctrlKey && !e.altKey) {
    // As in the reference: Enter pastes once and ends the copy.
    e.preventDefault();
    e.stopPropagation();
    paste().then(() => hasMarquee() && cancelMarquee());
    return;
  }
  if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
  const action = {
    KeyZ: () => undo(e.shiftKey),
    KeyY: () => undo(true),
    KeyC: () => copy(false),
    KeyX: () => copy(true),
    KeyV: () => paste(),
  }[e.code];
  if (!action || (e.shiftKey && e.code !== "KeyZ")) return;
  e.preventDefault();
  e.stopPropagation();
  action();
}

export function initEdit(statusFn) {
  setStatus = statusFn;
  onHistory(showHistory);
  onSelectionEnd(paintSelection);
  buildQat();
  document.addEventListener("keydown", onShortcut, true);
}
