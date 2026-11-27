// Anacleth Table, Home tab: Font and Alignment groups (GRD-FMT-001/003/005/006/007).
// The core applies the changes to the selected range (one undo step each); the buttons show
// the state of the active cell, and toggles follow it (bold on a bold cell removes bold).
import { backend } from "./bridge.js";
import { ask } from "./dialog.js";
import { markEdited } from "./files.js";
import { t } from "./i18n.js";
import { logger } from "./log.js";
import { closePop, palette, popover, STANDARD, THEME, TINTS, tint } from "./ui.js";
import {
  applyUpdate, FONT_NAMES, fontStack, getActive, getDefaultFont, getRange, isEditing, mergeAt, onSelectionSettled, selectRange,
} from "./table.js";

const log = logger("format");
let active = {}; // style of the active cell
let defaultFont = ["Calibri", 11];
const ui = {}; // controls to refresh: {fontBox, sizeBox, toggles: {bold: btn, ...}}
const last = { color: "C00000", fill: "FFFF00", border: "bottom" };
const border = { line: "thin", color: null };

const SIZES = [8, 9, 10, 10.5, 11, 12, 14, 16, 18, 20, 22, 24, 26, 28, 36, 48, 72];
const ICONS = {
  color: '<path d="M7 17 12 5l5 12M9 13h6"/>',
  fill: '<path d="m5 11 7-7 7 7-7 7z"/><path d="M19 13s2 2.5 2 3.5a2 2 0 0 1-4 0c0-1 2-3.5 2-3.5z"/>',
  border: '<rect x="4" y="4" width="16" height="16" stroke-dasharray="2 2.5"/><path d="M4 20h16" stroke-width="2.4"/>',
  grow: '<path d="M4 18 9 6l5 12M6 14h6M17 9V3M14 6h6"/>',
  shrink: '<path d="M4 18 9 6l5 12M6 14h6M14 5h6"/>',
  left: '<path d="M4 6h16M4 10h10M4 14h16M4 18h10"/>',
  center: '<path d="M4 6h16M7 10h10M4 14h16M7 18h10"/>',
  right: '<path d="M4 6h16M10 10h10M4 14h16M10 18h10"/>',
  top: '<path d="M4 4h16M12 8v12M8 12l4-4 4 4"/>',
  middle: '<path d="M4 12h16M12 3v5M12 16v5M9 6l3 2 3-2M9 18l3-2 3 2"/>',
  bottom: '<path d="M4 20h16M12 4v12M8 12l4 4 4-4"/>',
  wrap: '<path d="M4 6h16M4 12h13a3 3 0 0 1 0 6h-4M15 16l-2 2 2 2M4 18h6"/>',
  outdent: '<path d="M10 6h10M10 10h10M10 14h10M4 18h16M7 9l-3 3 3 3"/>',
  indent: '<path d="M10 6h10M10 10h10M10 14h10M4 18h16M4 9l3 3-3 3"/>',
  merge: '<rect x="3" y="5" width="18" height="14" rx="1.5"/><path d="M7 12h10M9 10l-2 2 2 2M15 10l2 2-2 2"/>',
};
const icon = (name) => `<svg viewBox="0 0 24 24" aria-hidden="true">${ICONS[name]}</svg>`;
const focusGrid = () => document.querySelector(".grid-wrap")?.focus();

// Shared with the other modules of Table (they import them from here).
export { closePop, palette, popover, STANDARD, THEME, TINTS, tint };

/* ---------- applying ---------- */

async function style(patch) {
  if (isEditing()) return;
  try {
    applyUpdate(await backend.tableStyle(getRange(), patch));
    markEdited();
  } catch (e) {
    log.warn(`style failed: ${e}`);
  }
  await refresh(getActive());
  focusGrid();
}

async function borders(preset) {
  last.border = preset;
  try {
    applyUpdate(await backend.tableBorder(getRange(), preset, border.line, border.color));
    markEdited();
  } catch (e) {
    log.warn(`border failed: ${e}`);
  }
  focusGrid();
}

const toggle = (field) => style({ [field]: !active[field] });

async function stepSize(dir) {
  const current = active.size ?? defaultFont[1];
  const next = dir > 0 ? SIZES.find((s) => s > current) ?? current : [...SIZES].reverse().find((s) => s < current) ?? current;
  if (next !== current) await style({ size: next });
}

/** Shows the state of the active cell on the buttons. */
async function refresh(cell) {
  if (!ui.fontBox) return;
  defaultFont = getDefaultFont();
  active = await backend.tableStyleOf(cell.row, cell.col).catch(() => ({}));
  if (document.activeElement !== ui.fontBox) ui.fontBox.value = active.font ?? defaultFont[0];
  if (document.activeElement !== ui.sizeBox) ui.sizeBox.value = String(active.size ?? defaultFont[1]);
  const on = {
    bold: active.bold, italic: active.italic, underline: Boolean(active.underline), strike: active.strike,
    left: active.hAlign === "left", center: active.hAlign === "center", right: active.hAlign === "right",
    top: active.vAlign === "top", middle: active.vAlign === "center", bottom: !active.vAlign, wrap: active.wrap,
    merge: Boolean(mergeAt(cell.row, cell.col)),
  };
  for (const [k, b] of Object.entries(ui.toggles)) b.setAttribute("aria-pressed", String(Boolean(on[k])));
}

/* ---------- merged cells (GRD-FMT-009) ---------- */

let setStatus = () => {};

async function merge(mode) {
  if (isEditing()) return;
  const g = getRange();
  let discard = false;
  for (;;) {
    try {
      const r = await backend.tableMerge(g, mode, discard);
      applyUpdate(r.update);
      selectRange(...r.range);
      markEdited();
      break;
    } catch (e) {
      const msg = String(e);
      if (msg === "DATA_LOSS" && !discard) {
        const { button } = await ask({
          title: t("merge.loss.title"),
          text: t("merge.loss.text"),
          buttons: [
            { id: "cancel", label: t("btn.cancel") },
            { id: "ok", label: t("btn.ok"), primary: true },
          ],
        });
        log.info(`merge would discard content: user chose ${button}`);
        if (button !== "ok") break;
        discard = true;
        continue;
      }
      if (msg === "SINGLE") setStatus(t("merge.single"));
      else setStatus(t("merge.error", { msg }), true);
      break;
    }
  }
  await refresh(getActive());
  focusGrid();
}

async function unmerge() {
  if (isEditing()) return;
  try {
    const r = await backend.tableUnmerge(getRange());
    applyUpdate(r.update);
    selectRange(...r.range);
    markEdited();
  } catch (e) {
    if (String(e) !== "NOTHING") log.warn(`unmerge failed: ${e}`);
  }
  await refresh(getActive());
  focusGrid();
}

/** Merge & Center as the reference: on a merged cell it splits it again. */
const mergeCenter = () => (mergeAt(getActive().row, getActive().col) ? unmerge() : merge("center"));

/* ---------- building blocks ---------- */

function btn(content, tip, onClick, cls = "fbtn") {
  const b = document.createElement("button");
  b.className = cls;
  b.innerHTML = content;
  b.title = tip;
  b.addEventListener("mousedown", (e) => e.preventDefault()); // keep the grid's selection focus
  b.addEventListener("click", onClick);
  return b;
}

/** A button that applies the last choice, with an arrow that opens the choices. */
function split(main, tip, menuTip, onMain, onMenu) {
  const wrap = document.createElement("span");
  wrap.className = "split";
  const a = btn(main, tip, onMain);
  const b = btn('<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m7 10 5 5 5-5"/></svg>', menuTip, () => onMenu(wrap), "fbtn arrow");
  wrap.append(a, b);
  return { wrap, main: a };
}

function colorBar(b, hex) {
  b.style.setProperty("--bar", hex ? `#${hex}` : "transparent");
}

/* ---------- groups ---------- */

/** The Font group: font, size, bold/italic/underline/strike, colors, borders. */
export function fontGroup() {
  const g = document.createElement("div");
  g.className = "group fontgroup";
  const row1 = document.createElement("div");
  row1.className = "frow";
  const row2 = document.createElement("div");
  row2.className = "frow";

  // Font and size: a field plus a drop-down with every choice. The field also accepts any
  // value (a font that is not installed is kept and substituted). A <datalist> is not used:
  // it filters on the current text, so with "Calibri" in the field it offered only Calibri.
  const fontBox = document.createElement("input");
  fontBox.className = "fontname";
  fontBox.title = t("fmt.font.tip");
  const sizeBox = document.createElement("input");
  sizeBox.className = "fontsize";
  sizeBox.title = t("fmt.size.tip");
  sizeBox.inputMode = "decimal";
  const combo = (box, values, tip, pick, look = () => ({})) => {
    const wrap = document.createElement("span");
    wrap.className = "combo";
    const arrow = btn('<svg viewBox="0 0 24 24" aria-hidden="true"><path d="m7 10 5 5 5-5"/></svg>', tip, () =>
      popover(wrap, (pop) => {
        pop.classList.add("combo-pop");
        for (const v of values) {
          const item = document.createElement("button");
          item.className = "menu-item";
          item.textContent = String(v);
          Object.assign(item.style, look(v));
          if (String(v) === box.value) item.setAttribute("aria-current", "true");
          item.addEventListener("click", () => {
            closePop();
            box.value = String(v);
            pick();
          });
          pop.append(item);
        }
        pop.querySelector("[aria-current]")?.scrollIntoView({ block: "center" });
      }),
      "fbtn arrow",
    );
    box.addEventListener("focus", () => box.select());
    wrap.append(box, arrow);
    return wrap;
  };
  const commitFont = () => {
    const v = fontBox.value.trim();
    if (v && v !== (active.font ?? defaultFont[0])) style({ font: v === defaultFont[0] ? null : v });
  };
  const commitSize = () => {
    const v = Number(sizeBox.value.replace(",", "."));
    if (v >= 1 && v <= 409 && v !== (active.size ?? defaultFont[1])) style({ size: v === defaultFont[1] ? null : v });
    else sizeBox.value = String(active.size ?? defaultFont[1]);
  };
  for (const [box, commit] of [[fontBox, commitFont], [sizeBox, commitSize]]) {
    box.addEventListener("change", commit);
    box.addEventListener("keydown", (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        commit();
      } else if (e.key === "Escape") {
        refresh(getActive());
        focusGrid();
      }
    });
  }
  row1.append(
    combo(fontBox, FONT_NAMES, t("fmt.font.menu"), commitFont, (name) => ({ fontFamily: fontStack(name), fontSize: "14px" })),
    combo(sizeBox, SIZES, t("fmt.size.menu"), commitSize),
  );
  row1.append(btn(icon("grow"), t("fmt.grow.tip"), () => stepSize(1)), btn(icon("shrink"), t("fmt.shrink.tip"), () => stepSize(-1)));

  const toggles = {
    bold: btn("<b>G</b>", `${t("fmt.bold")} (Ctrl+B)`, () => toggle("bold")),
    italic: btn("<i>C</i>", `${t("fmt.italic")} (Ctrl+I)`, () => toggle("italic")),
    underline: btn("<u>S</u>", `${t("fmt.underline")} (Ctrl+U)`, () => style({ underline: active.underline ? null : "single" })),
    strike: btn("<s>ab</s>", `${t("fmt.strike")} (Ctrl+5)`, () => toggle("strike")),
  };
  if (t("fmt.bold.letter") === "B") {
    toggles.bold.innerHTML = "<b>B</b>";
    toggles.italic.innerHTML = "<i>I</i>";
    toggles.underline.innerHTML = "<u>U</u>";
  }
  row2.append(...Object.values(toggles));

  const borderBtn = split(icon("border"), t("fmt.border.tip"), t("fmt.border.menu"), () => borders(last.border), (anchor) =>
    popover(anchor, (pop) => {
      pop.classList.add("border-pop");
      for (const p of ["bottom", "top", "left", "right", "none", "all", "outside", "thick_outside", "double_bottom", "top_bottom", "inside"]) {
        const b = document.createElement("button");
        b.className = "menu-item";
        b.textContent = t(`fmt.border.${p}`);
        b.addEventListener("click", () => {
          closePop();
          borders(p);
        });
        pop.append(b);
      }
      const line = document.createElement("label");
      line.className = "menu-field";
      line.innerHTML = `<span>${t("fmt.border.line")}</span>`;
      const sel = document.createElement("select");
      for (const l of ["thin", "medium", "thick", "dashed", "dotted", "double", "hair"]) sel.add(new Option(t(`fmt.line.${l}`), l));
      sel.value = border.line;
      sel.addEventListener("change", () => (border.line = sel.value));
      line.append(sel);
      const color = document.createElement("label");
      color.className = "menu-field";
      color.innerHTML = `<span>${t("fmt.border.color")}</span><input type="color" value="#${border.color ?? "000000"}">`;
      color.lastChild.addEventListener("change", (e) => (border.color = e.target.value.slice(1).toUpperCase()));
      pop.append(line, color);
    }),
  );
  const colorBtn = split(icon("color"), t("fmt.color.tip"), t("fmt.color.menu"), () => style({ color: last.color }), (anchor) =>
    popover(anchor, (pop) =>
      palette(pop, {
        autoLabel: t("fmt.color.auto"),
        onPick: (hex) => {
          if (hex) {
            last.color = hex;
            colorBar(colorBtn.main, hex);
          }
          style({ color: hex });
        },
      }),
    ),
  );
  const fillBtn = split(icon("fill"), t("fmt.fill.tip"), t("fmt.fill.menu"), () => style({ fill: last.fill }), (anchor) =>
    popover(anchor, (pop) =>
      palette(pop, {
        autoLabel: t("fmt.fill.none"),
        onPick: (hex) => {
          if (hex) {
            last.fill = hex;
            colorBar(fillBtn.main, hex);
          }
          style({ fill: hex });
        },
      }),
    ),
  );
  colorBtn.main.classList.add("bar");
  fillBtn.main.classList.add("bar");
  colorBar(colorBtn.main, last.color);
  colorBar(fillBtn.main, last.fill);
  row2.append(borderBtn.wrap, fillBtn.wrap, colorBtn.wrap);

  g.append(row1, row2);
  g.insertAdjacentHTML("beforeend", `<span class="label">${t("group.font")}</span>`);
  Object.assign(ui, { fontBox, sizeBox });
  ui.toggles = Object.assign(ui.toggles ?? {}, toggles);
  refresh(getActive());
  return g;
}

/** The Alignment group: vertical and horizontal alignment, wrap, indent. */
export function alignGroup() {
  const g = document.createElement("div");
  g.className = "group fontgroup aligngroup";
  const row1 = document.createElement("div");
  row1.className = "frow";
  const row2 = document.createElement("div");
  row2.className = "frow";
  const set = (field, value, current) => style({ [field]: current === value ? null : value });
  const toggles = {
    top: btn(icon("top"), t("fmt.align.top"), () => set("vAlign", "top", active.vAlign)),
    middle: btn(icon("middle"), t("fmt.align.middle"), () => set("vAlign", "center", active.vAlign)),
    bottom: btn(icon("bottom"), t("fmt.align.bottom"), () => style({ vAlign: null })),
    wrap: btn(icon("wrap"), t("fmt.wrap"), () => toggle("wrap")),
    left: btn(icon("left"), t("fmt.align.left"), () => set("hAlign", "left", active.hAlign)),
    center: btn(icon("center"), t("fmt.align.center"), () => set("hAlign", "center", active.hAlign)),
    right: btn(icon("right"), t("fmt.align.right"), () => set("hAlign", "right", active.hAlign)),
  };
  const mergeBtn = split(icon("merge"), t("merge.center.tip"), t("merge.menu"), mergeCenter, (anchor) =>
    popover(anchor, (pop) => {
      pop.classList.add("border-pop");
      for (const [label, fn] of [
        [t("merge.center"), () => merge("center")],
        [t("merge.across"), () => merge("across")],
        [t("merge.cells"), () => merge("cells")],
        [t("merge.unmerge"), unmerge],
      ]) {
        const x = document.createElement("button");
        x.className = "menu-item";
        x.textContent = label;
        x.addEventListener("mousedown", (e) => e.preventDefault());
        x.addEventListener("click", () => {
          closePop();
          fn();
        });
        pop.append(x);
      }
    }),
  );
  toggles.merge = mergeBtn.main;
  row1.append(toggles.top, toggles.middle, toggles.bottom, toggles.wrap, mergeBtn.wrap);
  row2.append(
    toggles.left, toggles.center, toggles.right,
    btn(icon("outdent"), t("fmt.indent.less"), () => style({ indentBy: -1 })),
    btn(icon("indent"), t("fmt.indent.more"), () => style({ indentBy: 1, ...(active.hAlign ? {} : { hAlign: "left" }) })),
  );
  g.append(row1, row2);
  g.insertAdjacentHTML("beforeend", `<span class="label">${t("group.alignment")}</span>`);
  ui.toggles = Object.assign(ui.toggles ?? {}, toggles);
  refresh(getActive());
  return g;
}

/** Ctrl+B / I / U, Ctrl+5 strikethrough, Ctrl+Shift+7 outline border, Ctrl+Shift+- no
 *  border (physical keys, so they work on any layout). */
function onShortcut(e) {
  if (!(e.ctrlKey || e.metaKey) || e.altKey || document.querySelector(".overlay")) return;
  const focus = document.activeElement;
  if (isEditing() || focus?.classList.contains("cell-editor") || focus?.id === "formula" || focus?.closest?.(".group")) return;
  const action = e.shiftKey
    ? { Digit7: () => borders("outside"), Minus: () => borders("none") }[e.code]
    : {
        KeyB: () => toggle("bold"),
        KeyI: () => toggle("italic"),
        KeyU: () => style({ underline: active.underline ? null : "single" }),
        Digit5: () => toggle("strike"),
      }[e.code];
  if (!action) return;
  e.preventDefault();
  e.stopPropagation();
  action();
}

export function initFormat(statusFn = () => {}) {
  setStatus = statusFn;
  onSelectionSettled(refresh);
  document.addEventListener("keydown", onShortcut, true);
}
