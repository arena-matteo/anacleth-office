// Anacleth Scribe: the table commands' interface (stage 7f). Insert › Table (grid and Insert
// Table dialog, PAG-TBL-001), the contextual tabs Table Design (styles, style options, shading,
// borders: PAG-TBL-007/008) and Table Layout (select, insert and delete rows and columns,
// merge and split, sizes, AutoFit, alignment, header rows: PAG-TBL-003..006), the Table
// Properties dialog and the table entries of the right-click menu.
import { t } from "../i18n.js";
import { logger } from "../log.js";
import { el, sheetDialog } from "../sheetdlg.js";
import { closePop, palette, popover } from "../ui.js";
import { contextTab } from "../context.js";
import { getView, onChange } from "./doc.js";
import { cm, parseLength } from "./dialogs.js";
import { sectionHere } from "./pagesetup.js";
import { schema } from "./schema.js";
import {
  BUILTIN_TABLE, DEFAULT_LOOK, alignCells, applyBorders, applyTableStyle, autoFit, deleteCells, deleteRowsCols, distribute, galleryTableStyles, gridlinesShown,
  insertRowsCols, insertTable, lookOf, mergeSelected, selectPart, selectedCells, setColumnWidth, setGridlines, setRowHeight, setTable,
  shadeCells, splitInto, splitTable, tableAt, tableLook, tableSpaceAt, textWidthAt, toggleHeaderRows,
} from "./tables.js";

const log = logger("scribe-table");

/* ---------- small pieces ---------- */

const ICONS = {
  table: '<rect x="3" y="4" width="18" height="16" rx="1.5"/><path d="M3 9h18M3 14.5h18M9 4v16M15 4v16"/>',
  select: '<rect x="4" y="4" width="16" height="16" rx="1" stroke-dasharray="2 2"/><path d="M10 9l6 4-3 .8 1.6 3-1.4.7-1.6-3-2 1.9z"/>',
  grid: '<rect x="3" y="4" width="18" height="16" rx="1" stroke-dasharray="2 2"/><path d="M3 12h18M12 4v16" stroke-dasharray="2 2"/>',
  props: '<rect x="3" y="4" width="18" height="16" rx="1.5"/><path d="M3 9h18M9 9v11"/><circle cx="16" cy="15" r="2.5"/>',
  del: '<rect x="3" y="4" width="18" height="16" rx="1.5"/><path d="M3 9h18M9 4v16"/><path d="m13 12 5 5m0-5-5 5" stroke="#c0392b"/>',
  above: '<rect x="3" y="11" width="18" height="9" rx="1"/><path d="M3 15.5h18M9 11v9M15 11v9"/><path d="M12 3v6M9 6h6" stroke="#2f6fae"/>',
  below: '<rect x="3" y="4" width="18" height="9" rx="1"/><path d="M3 8.5h18M9 4v9M15 4v9"/><path d="M12 15v6M9 18h6" stroke="#2f6fae"/>',
  left: '<rect x="11" y="3" width="10" height="18" rx="1"/><path d="M16 3v18M11 9h10M11 15h10"/><path d="M3 12h6M6 9v6" stroke="#2f6fae"/>',
  right: '<rect x="3" y="3" width="10" height="18" rx="1"/><path d="M8 3v18M3 9h10M3 15h10"/><path d="M15 12h6M18 9v6" stroke="#2f6fae"/>',
  merge: '<rect x="3" y="5" width="18" height="14" rx="1"/><path d="M7 12h10M7 12l2-2m-2 2 2 2M17 12l-2-2m2 2-2 2"/>',
  split: '<rect x="3" y="5" width="18" height="14" rx="1"/><path d="M12 5v14"/><path d="M5 12h4M15 12h4" stroke="#2f6fae"/>',
  splittable: '<rect x="3" y="3" width="18" height="7" rx="1"/><rect x="3" y="14" width="18" height="7" rx="1"/><path d="M12 3v7M12 14v7"/>',
  autofit: '<rect x="3" y="5" width="18" height="14" rx="1"/><path d="M12 5v14"/><path d="M5 12h5m-2-2 2 2-2 2M19 12h-5m2-2-2 2 2 2"/>',
  distrows: '<rect x="4" y="3" width="16" height="18" rx="1"/><path d="M4 9h16M4 15h16"/><path d="M22 4v16M21 6l1-2 1 2M21 18l1 2 1-2"/>',
  distcols: '<rect x="3" y="4" width="18" height="16" rx="1"/><path d="M9 4v16M15 4v16"/><path d="M4 22h16M6 21l-2 1 2 1M18 21l2 1-2 1"/>',
  header: '<rect x="3" y="4" width="18" height="16" rx="1.5"/><path d="M3 9h18" /><rect x="3" y="4" width="18" height="5" fill="currentColor" opacity=".35"/><path d="M9 9v11M15 9v11"/>',
  shading: '<path d="M5 14 12 4l7 10a7 7 0 0 1-14 0z"/>',
  borders: '<rect x="4" y="4" width="16" height="16"/><path d="M4 12h16M12 4v16" stroke-dasharray="2 2"/>',
};

export function cmd(icon, label, fn, tip = label, small = false) {
  const b = el("button", { className: small ? "cmd small" : "cmd", title: tip });
  b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${ICONS[icon] ?? icon}</svg><span></span>`;
  b.querySelector("span").textContent = label;
  b.addEventListener("mousedown", (e) => e.preventDefault());
  b.addEventListener("click", (e) => fn(e.currentTarget));
  return b;
}
export function group(label, ...kids) {
  const g = el("div", { className: "group" });
  g.append(el("div", { className: "cmds" }, ...kids), el("span", { className: "label", textContent: label }));
  return g;
}
export function stack(...kids) {
  return el("div", { className: "stack" }, ...kids);
}
/** A menu of [label, run, checked, hint] items; null = separator, string = heading. */
export function menu(anchor, items) {
  popover(anchor, (pop) => {
    pop.classList.add("border-pop");
    for (const it of items) {
      if (it === null) {
        pop.append(el("div", { className: "menu-sep" }));
        continue;
      }
      if (typeof it === "string") {
        pop.append(el("div", { className: "menu-head", textContent: it }));
        continue;
      }
      const [label, fn, on, hint, disabled] = it;
      const x = el("button", { className: "menu-item", disabled: Boolean(disabled) });
      x.innerHTML = "<span></span><kbd></kbd>";
      x.firstChild.textContent = label;
      x.lastChild.textContent = on ? "✓" : (hint ?? "");
      x.addEventListener("mousedown", (e) => e.preventDefault());
      x.addEventListener("click", () => {
        closePop();
        fn();
      });
      pop.append(x);
    }
  });
}

export const sectWidth = () => {
  const s = sectionHere().sect;
  return s.w - s.left - s.right - (s.gutter || 0);
};
/** Text width (twips) for a new table, at the cursor (a cell's, inside a table). */
function textWidth() {
  return textWidthAt(getView().state, sectWidth());
}
/** Width (twips) the current table can take (new columns, AutoFit to window). */
function tableSpace() {
  return tableSpaceAt(getView().state, sectWidth());
}

const state = () => getView().state;
const at = () => tableAt(state());

/* ---------- Insert › Table ---------- */

/** Insert › Tables: the grid, Insert Table…, and Quick tables with the product's styles. */
export function insertTableGroup() {
  const b = cmd("table", t("scribe.tbl.table"), (anchor) => tableGridMenu(anchor), t("scribe.tbl.table.tip"));
  return group(t("scribe.tbl.group.tables"), b);
}

function tableGridMenu(anchor) {
  popover(anchor, (pop) => {
    pop.classList.add("tbl-grid-pop", "border-pop");
    const title = el("p", { className: "tg-title", textContent: t("scribe.tbl.insert.title") });
    const grid = el("div", { className: "tg-grid" });
    const cells = [];
    const mark = (r, c) => {
      for (const x of cells) x.el.classList.toggle("on", x.r <= r && x.c <= c);
      title.textContent = r >= 0 ? t("scribe.tbl.insert.size", { c: c + 1, r: r + 1 }) : t("scribe.tbl.insert.title");
    };
    for (let r = 0; r < 8; r++)
      for (let c = 0; c < 10; c++) {
        const x = el("button", { className: "tg-cell", type: "button", title: `${c + 1}×${r + 1}` });
        x.addEventListener("mouseenter", () => mark(r, c));
        x.addEventListener("focus", () => mark(r, c));
        x.addEventListener("mousedown", (e) => e.preventDefault());
        x.addEventListener("click", () => {
          closePop();
          insertTable(r + 1, c + 1, { width: textWidth(), styleRef: BUILTIN_TABLE.find((s) => s.id === "TableGrid") && { ...BUILTIN_TABLE.find((s) => s.id === "TableGrid"), latent: true } });
        });
        cells.push({ el: x, r, c });
        grid.append(x);
      }
    grid.addEventListener("mouseleave", () => mark(-1, -1));
    const more = el("button", { className: "menu-item", textContent: `${t("scribe.tbl.insert.dialog")}…` });
    more.addEventListener("mousedown", (e) => e.preventDefault());
    more.addEventListener("click", () => {
      closePop();
      openInsertTable();
    });
    const lines = el("button", { className: "menu-item", textContent: gridlinesShown() ? `✓ ${t("scribe.tbl.gridlines")}` : t("scribe.tbl.gridlines") });
    lines.addEventListener("mousedown", (e) => e.preventDefault());
    lines.addEventListener("click", () => {
      closePop();
      setGridlines(!gridlinesShown(), getView());
    });
    pop.append(title, grid, el("div", { className: "menu-sep" }), more, lines);
  });
}

let lastInsert = { cols: 5, rows: 2, fit: "fixed" };
async function openInsertTable() {
  const cols = el("input", { type: "number", min: "1", max: "63", value: String(lastInsert.cols) });
  const rows = el("input", { type: "number", min: "1", max: "500", value: String(lastInsert.rows) });
  const fitName = "tbl-fit";
  const radio = (v, label) => {
    const r = el("input", { type: "radio", name: fitName, value: v, checked: lastInsert.fit === v });
    return { r, row: el("label", { className: "check" }, r, el("span", { textContent: label })) };
  };
  const fixed = radio("fixed", t("scribe.tbl.fit.fixedcol"));
  const width = el("input", { type: "text", value: t("scribe.tbl.auto") });
  const contents = radio("contents", t("scribe.tbl.fit.contents"));
  const window_ = radio("window", t("scribe.tbl.fit.window"));
  const body = el(
    "div",
    { className: "tbl-dialog" },
    el("fieldset", {}, el("legend", { textContent: t("scribe.tbl.size") }), el("label", { className: "fc-row" }, el("span", { textContent: t("scribe.tbl.cols") }), cols), el("label", { className: "fc-row" }, el("span", { textContent: t("scribe.tbl.rows") }), rows)),
    el("fieldset", {}, el("legend", { textContent: t("scribe.tbl.fit.title") }), el("div", { className: "fc-row" }, fixed.row, width), contents.row, window_.row),
  );
  const r = await sheetDialog({ title: t("scribe.tbl.insert.dialog"), body, cls: "pg-small", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  if (r !== "ok") return getView().focus();
  const c = Math.max(1, Math.min(63, Number(cols.value) || 1));
  const n = Math.max(1, Math.min(500, Number(rows.value) || 1));
  const fit = [fixed, contents, window_].find((x) => x.r.checked)?.r.value ?? "fixed";
  lastInsert = { cols: c, rows: n, fit };
  const colWidth = fit === "fixed" ? parseLength(width.value) : null;
  const grid = BUILTIN_TABLE.find((s) => s.id === "TableGrid");
  insertTable(n, c, { width: textWidth(), colWidth: colWidth && colWidth > 0 ? colWidth : null, autofit: fit, styleRef: { ...grid, latent: true } });
}

/* ---------- Table Design ---------- */

let pen = { val: "single", sz: 4, color: "auto" }; // the border the Borders menu draws

/** A small preview of a table style (its real cell look, scaled down). */
function stylePreview(st) {
  const doc = state().doc;
  const rows = 5;
  const cols = 5;
  const fake = schema.nodes.table.create(
    { style: st.id, grid: Array(cols).fill(900), look: { ...DEFAULT_LOOK } },
    Array.from({ length: rows }, () => schema.nodes.table_row.create(null, Array.from({ length: cols }, () => schema.nodes.table_cell.create(null, schema.nodes.paragraph.create())))),
  );
  const look = tableLook(doc, fake);
  const table = el("table", { className: "tstyle-mini" });
  Object.assign(table.style, { borderCollapse: "collapse", width: "100%", height: "100%", tableLayout: "fixed" });
  const body = el("tbody");
  const offs = [...look.cells.keys()].sort((a, b) => a - b);
  for (let r = 0; r < rows; r++) {
    const tr = el("tr");
    for (let c = 0; c < cols; c++) {
      const l = look.cells.get(offs[r * cols + c]);
      const td = el("td");
      td.style.cssText = l?.style ?? "";
      // Lines as thin as the tile allows; the text as a short bar in the style's colour
      for (const side of ["Top", "Bottom", "Left", "Right"]) {
        const v = td.style[`border${side}Style`];
        if (v && v !== "none") td.style[`border${side}Width`] = v === "double" ? "3px" : "1px";
      }
      td.style.padding = "0";
      td.style.height = "6px";
      td.innerHTML = `<i style="display:block;height:2px;margin:2px 3px;background:currentColor;opacity:.55;${/--tbl-b:700/.test(l?.style ?? "") ? "opacity:.9;" : ""}"></i>`;
      tr.append(td);
    }
    body.append(tr);
  }
  table.append(body);
  return table;
}

const styleLabel = (st) => {
  const k = `scribe.tstyle.${st.id.replace(/\d+$/, "")}`;
  const s = t(k);
  return s === k ? st.name : s;
};

function styleTile(st, current) {
  const b = el("button", { className: "tstyle-tile", title: styleLabel(st) });
  b.append(stylePreview(st));
  b.setAttribute("aria-current", String(current));
  b.addEventListener("mousedown", (e) => e.preventDefault());
  b.addEventListener("click", () => {
    closePop();
    applyTableStyle(st);
  });
  return b;
}

function designGroups() {
  const a = at();
  if (!a) return [];
  const look = lookOf(a.node);
  const check = (key, label) => {
    const x = el("input", { type: "checkbox", checked: Boolean(key.startsWith("no") ? !look[key] : look[key]) });
    x.addEventListener("change", () => {
      const tbl = at();
      if (!tbl) return;
      const cur = lookOf(tbl.node);
      setTable(() => ({ look: { ...cur, [key]: key.startsWith("no") ? !x.checked : x.checked } }), `table look ${key}`);
    });
    return el("label", { className: "tbl-check" }, x, el("span", { textContent: label }));
  };
  const options = group(
    t("scribe.tbl.group.options"),
    el(
      "div",
      { className: "tbl-options" },
      check("firstRow", t("scribe.tbl.look.firstRow")),
      check("firstColumn", t("scribe.tbl.look.firstColumn")),
      check("lastRow", t("scribe.tbl.look.lastRow")),
      check("lastColumn", t("scribe.tbl.look.lastColumn")),
      check("noHBand", t("scribe.tbl.look.bandRows")),
      check("noVBand", t("scribe.tbl.look.bandCols")),
    ),
  );
  const list = galleryTableStyles(state().doc);
  const cur = a.node.attrs.style;
  const isCur = (st) => !st.latent && st.id === cur;
  const tiles = el("div", { className: "tstyle-gallery" }, ...list.slice(0, 5).map((st) => styleTile(st, isCur(st))));
  const more = el("button", { className: "cmd small", title: t("scribe.tbl.styles.more"), textContent: "▾" });
  more.addEventListener("mousedown", (e) => e.preventDefault());
  more.addEventListener("click", () =>
    popover(more, (pop) => {
      const g = el("div", { className: "tstyle-more" }, ...galleryTableStyles(state().doc).map((st) => styleTile(st, isCur(st))));
      const clear = el("button", { className: "menu-item", textContent: t("scribe.tbl.styles.clear") });
      clear.addEventListener("mousedown", (e) => e.preventDefault());
      clear.addEventListener("click", () => {
        closePop();
        applyTableStyle(null);
      });
      pop.append(g, el("div", { className: "menu-sep" }), clear);
    }),
  );
  const styles = group(t("scribe.tbl.group.styles"), tiles, more);
  const shading = group(
    t("scribe.tbl.group.shading"),
    cmd("shading", t("scribe.tbl.shading"), (anchor) =>
      popover(anchor, (pop) => palette(pop, { autoLabel: t("scribe.tbl.noColor"), onPick: (hex) => shadeCells(hex) })),
    ),
  );
  // Borders: the pen (style, width, colour) and where to draw it
  const styleSel = el("select", { title: t("scribe.tbl.pen.style") });
  for (const v of ["single", "double", "dotted", "dashed", "thick"]) styleSel.add(new Option(t(`scribe.tbl.pen.${v}`), v));
  styleSel.value = pen.val;
  styleSel.addEventListener("change", () => (pen = { ...pen, val: styleSel.value }));
  const sizeSel = el("select", { title: t("scribe.tbl.pen.width") });
  for (const sz of [2, 4, 6, 8, 12, 18, 24]) sizeSel.add(new Option(`${sz / 8} pt`, String(sz)));
  sizeSel.value = String(pen.sz);
  sizeSel.addEventListener("change", () => (pen = { ...pen, sz: Number(sizeSel.value) }));
  const colorBtn = el("button", { className: "cmd small", title: t("scribe.tbl.pen.color") });
  const swatch = () => (colorBtn.innerHTML = `<span style="display:inline-block;width:28px;height:6px;border-radius:2px;background:${pen.color === "auto" ? "#000" : `#${pen.color}`}"></span>`);
  swatch();
  colorBtn.addEventListener("mousedown", (e) => e.preventDefault());
  colorBtn.addEventListener("click", () =>
    popover(colorBtn, (pop) =>
      palette(pop, {
        autoLabel: t("scribe.tbl.auto"),
        onPick: (hex) => {
          pen = { ...pen, color: hex ?? "auto" };
          swatch();
        },
      }),
    ),
  );
  const line = () => ({ val: pen.val, sz: pen.sz, color: pen.color, space: 0, x: null });
  const bordersBtn = cmd("borders", t("scribe.tbl.borders"), (anchor) =>
    menu(anchor, [
      [t("scribe.tbl.b.all"), () => applyBorders("all", line())],
      [t("scribe.tbl.b.outside"), () => applyBorders("outside", line())],
      [t("scribe.tbl.b.inside"), () => applyBorders("inside", line())],
      [t("scribe.tbl.b.none"), () => applyBorders("none", line())],
      null,
      [t("scribe.tbl.b.top"), () => applyBorders("top", line())],
      [t("scribe.tbl.b.bottom"), () => applyBorders("bottom", line())],
      [t("scribe.tbl.b.left"), () => applyBorders("left", line())],
      [t("scribe.tbl.b.right"), () => applyBorders("right", line())],
      [t("scribe.tbl.b.insideH"), () => applyBorders("insideH", line())],
      [t("scribe.tbl.b.insideV"), () => applyBorders("insideV", line())],
      null,
      [t("scribe.tbl.gridlines"), () => setGridlines(!gridlinesShown(), getView()), gridlinesShown()],
    ]),
  );
  const borders = group(t("scribe.tbl.group.borders"), el("div", { className: "tbl-border-line" }, styleSel, sizeSel, colorBtn), bordersBtn);
  return [options, styles, shading, borders];
}

/* ---------- Table Layout ---------- */

const ALIGN9 = [
  ["top", "left"], ["top", "center"], ["top", "right"],
  ["center", "left"], ["center", "center"], ["center", "right"],
  ["bottom", "left"], ["bottom", "center"], ["bottom", "right"],
];
function alignIcon(v, h) {
  const y = v === "top" ? 4 : v === "center" ? 7 : 10;
  const x1 = h === "left" ? 3 : h === "center" ? 5 : 7;
  return `<svg viewBox="0 0 18 16" aria-hidden="true"><rect x=".5" y=".5" width="17" height="15" rx="1" fill="none" stroke="#9aa5b1"/><path d="M${x1} ${y}h8M${x1} ${y + 2.5}h8" stroke="currentColor" stroke-width="1.4"/></svg>`;
}

function layoutGroups() {
  const a = at();
  if (!a) return [];
  const tableG = group(
    t("scribe.tbl.group.table"),
    cmd("select", t("scribe.tbl.select"), (anchor) =>
      menu(anchor, [
        [t("scribe.tbl.sel.cell"), () => selectPart("cell")],
        [t("scribe.tbl.sel.col"), () => selectPart("col")],
        [t("scribe.tbl.sel.row"), () => selectPart("row")],
        [t("scribe.tbl.sel.table"), () => selectPart("table")],
      ]),
    ),
    cmd("grid", t("scribe.tbl.gridlines"), () => {
      setGridlines(!gridlinesShown(), getView());
      contextTab.refresh("table");
    }),
    cmd("props", t("scribe.tbl.props"), () => openTableProperties()),
  );
  const rowsG = group(
    t("scribe.tbl.group.rowscols"),
    cmd("del", t("scribe.tbl.delete"), (anchor) => deleteMenu(anchor)),
    cmd("above", t("scribe.tbl.ins.above"), () => insertRowsCols("above")),
    cmd("below", t("scribe.tbl.ins.below"), () => insertRowsCols("below")),
    cmd("left", t("scribe.tbl.ins.left"), () => insertRowsCols("left", tableSpace())),
    cmd("right", t("scribe.tbl.ins.right"), () => insertRowsCols("right", tableSpace())),
  );
  const mergeG = group(
    t("scribe.tbl.group.merge"),
    cmd("merge", t("scribe.tbl.merge"), () => mergeSelected()),
    cmd("split", t("scribe.tbl.split"), () => openSplitCells()),
    cmd("splittable", t("scribe.tbl.splitTable"), () => splitTable()),
  );
  // Cell size: the selection's first row height and first column width
  const row = a.node.child(a.rect.top);
  const colW = a.node.attrs.grid[a.rect.left] ?? 0;
  const field = (label, value, apply) => {
    const x = el("input", { type: "text", value });
    x.addEventListener("keydown", (e) => {
      e.stopPropagation();
      if (e.key === "Enter") {
        e.preventDefault();
        x.blur();
      }
    });
    x.addEventListener("change", () => apply(x.value));
    return el("label", { className: "tbl-field" }, el("span", { textContent: label }), x);
  };
  const sizeG = group(
    t("scribe.tbl.group.size"),
    cmd("autofit", t("scribe.tbl.autofit"), (anchor) =>
      menu(anchor, [
        [t("scribe.tbl.fit.contents"), () => autoFit("contents", tableSpace())],
        [t("scribe.tbl.fit.window"), () => autoFit("window", tableSpace())],
        [t("scribe.tbl.fit.fixed"), () => autoFit("fixed", tableSpace())],
      ]),
    ),
    stack(
      field(t("scribe.tbl.height"), row.attrs.height ? cm(row.attrs.height) : t("scribe.tbl.auto"), (v) => {
        const tw = parseLength(v);
        setRowHeight(tw && tw > 0 ? tw : null, row.attrs.hRule === "exact" ? "exact" : "atLeast");
      }),
      field(t("scribe.tbl.width"), cm(colW), (v) => {
        const tw = parseLength(v);
        if (tw && tw > 0) setColumnWidth(tw);
      }),
    ),
    stack(cmd("distrows", t("scribe.tbl.distRows"), () => distribute("rows"), t("scribe.tbl.distRows"), true), cmd("distcols", t("scribe.tbl.distCols"), () => distribute("cols"), t("scribe.tbl.distCols"), true)),
  );
  const alignGrid = el("div", { className: "tbl-align-grid" });
  for (const [v, h] of ALIGN9) {
    const b = el("button", { title: t(`scribe.tbl.align.${v}.${h}`) });
    b.innerHTML = alignIcon(v, h);
    b.addEventListener("mousedown", (e) => e.preventDefault());
    b.addEventListener("click", () => alignCells(v, h));
    alignGrid.append(b);
  }
  const alignG = group(t("scribe.tbl.group.align"), alignGrid);
  const header = cmd("header", t("scribe.tbl.repeatHeader"), () => toggleHeaderRows());
  header.setAttribute("aria-pressed", String(Boolean(a.node.child(0).attrs.header)));
  const dataG = group(t("scribe.tbl.group.data"), header);
  return [tableG, rowsG, mergeG, sizeG, alignG, dataG];
}

function deleteMenu(anchor) {
  menu(anchor, [
    [`${t("scribe.tbl.del.cells")}…`, () => openDeleteCells()],
    [t("scribe.tbl.del.cols"), () => deleteRowsCols("cols")],
    [t("scribe.tbl.del.rows"), () => deleteRowsCols("rows")],
    [t("scribe.tbl.del.table"), () => deleteRowsCols("table")],
  ]);
}

/* ---------- dialogs ---------- */

async function openDeleteCells() {
  const opts = ["left", "up", "rows", "cols"];
  const radios = opts.map((v, i) => el("input", { type: "radio", name: "tbl-del", value: v, checked: i === 0 }));
  const body = el("div", { className: "tbl-dialog" }, ...radios.map((r) => el("label", { className: "check" }, r, el("span", { textContent: t(`scribe.tbl.delc.${r.value}`) }))));
  const r = await sheetDialog({ title: t("scribe.tbl.del.cells"), body, cls: "pg-small", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  if (r !== "ok") return getView().focus();
  deleteCells(radios.find((x) => x.checked)?.value ?? "left");
}

async function openSplitCells() {
  const a = at();
  if (!a) return;
  const cell = a.cellPos !== null ? state().doc.nodeAt(a.cellPos) : null;
  const cols = el("input", { type: "number", min: "1", max: "20", value: String(cell && cell.attrs.colspan > 1 ? cell.attrs.colspan : 2) });
  const rows = el("input", { type: "number", min: "1", max: "20", value: String(cell && cell.attrs.rowspan > 1 ? cell.attrs.rowspan : 1) });
  const body = el("div", { className: "tbl-dialog" }, el("label", { className: "fc-row" }, el("span", { textContent: t("scribe.tbl.cols") }), cols), el("label", { className: "fc-row" }, el("span", { textContent: t("scribe.tbl.rows") }), rows));
  const r = await sheetDialog({ title: t("scribe.tbl.split"), body, cls: "pg-small", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  if (r !== "ok") return getView().focus();
  splitInto(Number(cols.value) || 1, Number(rows.value) || 1);
}

/** Table Properties (PAG-TBL-009): table, row, column and cell. */
export async function openTableProperties(tab = "table") {
  const a = at();
  if (!a) return;
  const ta = a.node.attrs;
  const grid = ta.grid;
  const total = grid.reduce((s, w) => s + w, 0);
  const radios = (name, values, cur, label) => {
    const box = el("div", { className: "tbl-pick" });
    const rs = values.map((v) => {
      const r = el("input", { type: "radio", name, value: v, checked: v === cur });
      box.append(el("label", {}, r, el("span", { textContent: label(v) })));
      return r;
    });
    return { box, value: () => rs.find((r) => r.checked)?.value ?? cur };
  };
  const row = (label, ...ctrls) => el("div", { className: "fc-row" }, el("span", { textContent: label }), ...ctrls);

  // Table
  const wOn = el("input", { type: "checkbox", checked: Boolean(ta.width && ta.width.type !== "auto") });
  const wVal = el("input", { type: "text", value: ta.width?.type === "pct" ? `${Math.round(ta.width.w / 50)}` : cm(ta.width?.w || total) });
  const wUnit = el("select");
  wUnit.add(new Option(t("scribe.tbl.unit.cm"), "dxa"));
  wUnit.add(new Option(t("scribe.tbl.unit.pct"), "pct"));
  wUnit.value = ta.width?.type === "pct" ? "pct" : "dxa";
  const align = radios("tp-align", ["left", "center", "right"], ta.align ?? "left", (v) => t(`scribe.tbl.talign.${v}`));
  const indent = el("input", { type: "text", value: cm(ta.indent ?? 0) });
  const tablePane = el(
    "div",
    {},
    el("fieldset", {}, el("legend", { textContent: t("scribe.tbl.size") }), row("", el("label", { className: "check" }, wOn, el("span", { textContent: t("scribe.tbl.prefWidth") })), wVal, wUnit)),
    el("fieldset", {}, el("legend", { textContent: t("scribe.tbl.talign") }), align.box, row(t("scribe.tbl.indent"), indent)),
  );
  // Row
  const r0 = a.node.child(a.rect.top);
  const hOn = el("input", { type: "checkbox", checked: Boolean(r0.attrs.height) });
  const hVal = el("input", { type: "text", value: cm(r0.attrs.height || 0) });
  const hRule = el("select");
  hRule.add(new Option(t("scribe.tbl.rule.atLeast"), "atLeast"));
  hRule.add(new Option(t("scribe.tbl.rule.exact"), "exact"));
  hRule.value = r0.attrs.hRule === "exact" ? "exact" : "atLeast";
  const canSplit = el("input", { type: "checkbox", checked: !r0.attrs.cantSplit });
  const isHeader = el("input", { type: "checkbox", checked: Boolean(r0.attrs.header) });
  const rowPane = el(
    "div",
    {},
    el("p", { className: "pg-sub", textContent: t("scribe.tbl.rowsSel", { a: a.rect.top + 1, b: a.rect.bottom }) }),
    row("", el("label", { className: "check" }, hOn, el("span", { textContent: t("scribe.tbl.specHeight") })), hVal, el("span", { textContent: t("scribe.tbl.rule") }), hRule),
    el("label", { className: "check" }, canSplit, el("span", { textContent: t("scribe.tbl.canSplit") })),
    el("label", { className: "check" }, isHeader, el("span", { textContent: t("scribe.tbl.repeatHeader") })),
  );
  // Column
  const cVal = el("input", { type: "text", value: cm(grid[a.rect.left] ?? 0) });
  const colPane = el("div", {}, el("p", { className: "pg-sub", textContent: t("scribe.tbl.colsSel", { a: a.rect.left + 1, b: a.rect.right }) }), row(t("scribe.tbl.prefWidth"), cVal));
  // Cell
  const cell = a.cellPos !== null ? state().doc.nodeAt(a.cellPos) : null;
  const valign = radios("tp-valign", ["top", "center", "bottom"], cell?.attrs.valign ?? "top", (v) => t(`scribe.tbl.valign.${v}`));
  const look = tableLook(state().doc, a.node);
  const marOf = (k) => cell?.attrs.mar?.[k] ?? look.mar[k] ?? 0;
  const mar = Object.fromEntries(["top", "bottom", "left", "right"].map((k) => [k, el("input", { type: "text", value: cm(marOf(k)) })]));
  const noWrap = el("input", { type: "checkbox", checked: !cell?.attrs.noWrap });
  const cellPane = el(
    "div",
    {},
    el("fieldset", {}, el("legend", { textContent: t("scribe.tbl.valign") }), valign.box),
    el("fieldset", {}, el("legend", { textContent: t("scribe.tbl.cellMar") }), row(t("scribe.tbl.mar.top"), mar.top, el("span", { textContent: t("scribe.tbl.mar.left") }), mar.left), row(t("scribe.tbl.mar.bottom"), mar.bottom, el("span", { textContent: t("scribe.tbl.mar.right") }), mar.right)),
    el("label", { className: "check" }, noWrap, el("span", { textContent: t("scribe.tbl.wrap") })),
  );

  const panes = { table: tablePane, row: rowPane, col: colPane, cell: cellPane };
  const bar = el("div", { className: "fc-tabs", role: "tablist" });
  const host = el("div", { className: "fc-body" });
  const show = (name) => {
    host.replaceChildren(panes[name]);
    bar.querySelectorAll(".fc-tab").forEach((b) => b.setAttribute("aria-selected", String(b.dataset.tab === name)));
  };
  for (const name of Object.keys(panes)) {
    const b = el("button", { type: "button", className: "fc-tab", textContent: t(`scribe.tbl.tab.${name}`) });
    b.dataset.tab = name;
    b.addEventListener("click", () => show(name));
    bar.append(b);
  }
  show(tab);
  const body = el("div", { className: "tbl-dialog" }, bar, host);
  const r = await sheetDialog({ title: t("scribe.tbl.props"), body, cls: "tbl-props", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  if (r !== "ok") return getView().focus();

  // One undo step: the table, then rows, columns and cells of the selection
  const view = getView();
  const now = tableAt(view.state);
  if (!now) return;
  const tr = view.state.tr;
  const attrs = { ...now.node.attrs };
  if (wOn.checked) {
    if (wUnit.value === "pct") {
      const p = Math.max(1, Math.min(600, Number(String(wVal.value).replace(",", ".").replace("%", "")) || 100));
      attrs.width = { w: Math.round(p * 50), type: "pct" };
    } else {
      const tw = parseLength(wVal.value);
      if (tw && tw > 0) {
        attrs.width = { w: tw, type: "dxa" };
        // The columns follow the new width
        const sum = attrs.grid.reduce((s, w) => s + w, 0);
        attrs.grid = attrs.grid.map((w) => Math.max(200, Math.round((w * tw) / sum)));
      }
    }
  } else attrs.width = null;
  const al = align.value();
  attrs.align = al === "left" ? null : al;
  const ind = parseLength(indent.value);
  attrs.indent = al === "left" && ind !== null ? ind : null;
  const cw = parseLength(cVal.value);
  if (cw && cw > 0 && cw !== (grid[now.rect.left] ?? 0)) {
    attrs.grid = [...attrs.grid];
    for (let c = now.rect.left; c < now.rect.right; c++) attrs.grid[c] = cw;
  }
  tr.setNodeMarkup(now.pos, null, attrs);
  const h = parseLength(hVal.value);
  now.node.forEach((rw, off, i) => {
    if (i < now.rect.top || i >= now.rect.bottom) return;
    tr.setNodeMarkup(now.pos + 1 + off, null, {
      ...rw.attrs,
      height: hOn.checked && h > 0 ? h : null,
      hRule: hOn.checked && h > 0 ? hRule.value : null,
      cantSplit: canSplit.checked ? null : true,
      header: isHeader.checked ? true : null,
    });
  });
  const va = valign.value();
  const marVals = Object.fromEntries(Object.entries(mar).map(([k, x]) => [k, parseLength(x.value)]));
  const marChanged = Object.keys(marVals).some((k) => marVals[k] !== null && marVals[k] !== marOf(k));
  for (const c of selectedCells(view.state)) {
    const ca = { ...c.node.attrs, valign: va === "top" ? null : va, noWrap: noWrap.checked ? null : true };
    if (marChanged) ca.mar = Object.fromEntries(Object.entries(marVals).filter(([, v]) => v !== null));
    tr.setNodeMarkup(c.pos, null, ca);
  }
  // A header row must be one of the first rows: those above it become header rows too
  if (isHeader.checked) {
    const t2 = tr.doc.nodeAt(now.pos);
    t2.forEach((rw, off, i) => {
      if (i < now.rect.top && !rw.attrs.header) tr.setNodeMarkup(now.pos + 1 + off, null, { ...rw.attrs, header: true });
    });
  }
  view.dispatch(tr.scrollIntoView());
  view.focus();
  log.debug("table properties");
}

/* ---------- right-click menu entries ---------- */

/** Items for the text's right-click menu when the cursor is in a table. */
export function tableMenuItems() {
  if (!at()) return [];
  return [
    [t("scribe.tbl.ins.above"), () => insertRowsCols("above")],
    [t("scribe.tbl.ins.below"), () => insertRowsCols("below")],
    [t("scribe.tbl.ins.left"), () => insertRowsCols("left", tableSpace())],
    [t("scribe.tbl.ins.right"), () => insertRowsCols("right", tableSpace())],
    null,
    [`${t("scribe.tbl.del.cells")}…`, () => openDeleteCells()],
    [t("scribe.tbl.del.rows"), () => deleteRowsCols("rows")],
    [t("scribe.tbl.del.cols"), () => deleteRowsCols("cols")],
    [t("scribe.tbl.del.table"), () => deleteRowsCols("table")],
    null,
    [t("scribe.tbl.merge"), () => mergeSelected()],
    [`${t("scribe.tbl.split")}…`, () => openSplitCells()],
    null,
    [`${t("scribe.tbl.props")}…`, () => openTableProperties()],
  ];
}

/* ---------- the contextual tabs ---------- */

let shown = false;
let sig = "";
function update(st) {
  const a = tableAt(st);
  if (!a) {
    if (shown) contextTab.clear("table");
    shown = false;
    sig = "";
    return;
  }
  const next = `${a.pos}|${a.rect.top},${a.rect.left},${a.rect.bottom},${a.rect.right}|${JSON.stringify(a.node.attrs.look)}|${a.node.attrs.style}|${a.node.childCount}|${a.map.width}|${a.node.child(0).attrs.header}|${a.node.child(a.rect.top).attrs.height}|${a.node.attrs.grid[a.rect.left]}`;
  if (!shown) {
    contextTab.set("table", [
      { label: t("scribe.tbl.tab.design"), build: designGroups },
      { label: t("scribe.tbl.tab.layout"), build: layoutGroups },
    ]);
    shown = true;
    sig = next;
    return;
  }
  if (next !== sig) {
    sig = next;
    contextTab.refresh("table");
  }
}

export function initTableUi() {
  let timer = 0;
  onChange((st) => {
    clearTimeout(timer);
    timer = setTimeout(() => update(getView()?.state ?? st), 60);
  });
}
