// Anacleth Table: the Format Cells dialog (GRD-FMT-014), Ctrl+1. Tabs Number, Alignment,
// Font, Border and Fill show the active cell's values; OK sends only what was changed, and
// the core applies it to the whole selection as one undo step.
import { backend } from "./bridge.js";
import { ask } from "./dialog.js";
import { markEdited } from "./files.js";
import { STANDARD, THEME, TINTS, tint } from "./format.js";
import { t } from "./i18n.js";
import { logger } from "./log.js";
import { applyUpdate, FONT_NAMES, fontStack, getActive, getDefaultFont, getRange, isEditing, mergeAt, selectRange } from "./table.js";

const log = logger("formatcells");
let setStatus = () => {};
let numberLocale = "en";
let lastTab = "number";

const SAMPLE_DATE = 46343.5625; // 17 November 2026, 13:30
const SAMPLE_NUMBER = -1234.1;
const LINES = ["thin", "medium", "thick", "dashed", "dotted", "double", "hair"];
const SIZES = [8, 9, 10, 10.5, 11, 12, 14, 16, 18, 20, 22, 24, 26, 28, 36, 48, 72];

const el = (tag, props = {}, ...children) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...children);
  return e;
};
const labelled = (text, control) => el("label", { className: "fc-field" }, el("span", { textContent: text }), control);
const select = (options, value) => {
  const s = el("select");
  for (const [v, label] of options) s.add(new Option(label, v));
  s.value = value;
  return s;
};
const check = (text, checked) => {
  const box = el("input", { type: "checkbox", checked });
  return { box, label: el("label", { className: "check" }, box, text) };
};

/* ---------- number formats ---------- */

const CATEGORIES = ["general", "number", "currency", "date", "time", "percent", "scientific", "text", "custom"];

const dateCodes = () =>
  numberLocale === "it"
    ? ["m/d/yyyy", "dddd d mmmm yyyy", "d mmmm yyyy", "dd/mm/yyyy", "d/m/yy", "d-mmm-yy", "mmm-yy", "mmmm yyyy", "yyyy-mm-dd", "m/d/yyyy h:mm"]
    : ["m/d/yyyy", "dddd, mmmm d, yyyy", "mmmm d, yyyy", "mm/dd/yyyy", "m/d/yy", "d-mmm-yy", "mmm-yy", "mmmm yyyy", "yyyy-mm-dd", "m/d/yyyy h:mm"];
const TIME_CODES = ["h:mm", "h:mm:ss", "h:mm AM/PM", "h:mm:ss AM/PM", "mm:ss", "[h]:mm:ss"];
const CUSTOM_CODES = ["General", "0", "0.00", "#,##0", "#,##0.00", "#,##0;[Red]-#,##0", "0%", "0.00%", "0.00E+00", "@", '0 "pz"', "dd/mm/yyyy", "h:mm"];
const SYMBOLS = () => [["€", '"€" '], ["$", "$"], ["£", '"£"'], ["", ""]];

/** Code for the Number/Currency categories from their options. */
function numberCode({ decimals, thousands, negative, symbol = "" }) {
  const base = `${symbol}${thousands ? "#,##0" : "0"}${decimals > 0 ? `.${"0".repeat(decimals)}` : ""}`;
  if (negative === "red") return `${base};[Red]${base}`;
  if (negative === "red-minus") return `${base};[Red]-${base}`;
  if (negative === "parens") return `${base};(${base})`;
  return base;
}

/** The category and options a code belongs to (for showing the current format). */
function classify(code) {
  const c = code || "General";
  const bare = c.replace(/"[^"]*"/g, "").replace(/\[[^\]]*\]/g, "");
  const decimals = ((/\.(0+)/.exec(c) ?? [])[1] ?? "").length;
  if (c === "General") return { cat: "general" };
  if (c === "@") return { cat: "text" };
  if (/E[+-]/i.test(bare)) return { cat: "scientific", decimals };
  if (/%/.test(bare)) return { cat: "percent", decimals };
  if (/[hs]/i.test(bare) && !/[dy]/i.test(bare)) return { cat: "time", code: c };
  if (/[dy]/i.test(bare) || /m{3,}/i.test(bare)) return { cat: "date", code: c };
  const symbol = SYMBOLS().find(([s, p]) => s && c.startsWith(p));
  const first = c.split(";")[0];
  const neg = c.includes(";[Red]-") ? "red-minus" : c.includes(";[Red]") ? "red" : c.includes(";(") ? "parens" : "minus";
  const known = (cat, sym) => {
    const opts = { decimals, thousands: first.includes("#,##0"), negative: neg, symbol: sym };
    return numberCode(opts) === c ? { cat, ...opts } : null;
  };
  if (symbol) return known("currency", symbol[1]) ?? { cat: "custom", code: c };
  return known("number", "") ?? { cat: "custom", code: c };
}

async function sample(code, value = null) {
  const a = getActive();
  try {
    return await backend.tableFormatSample(a.row, a.col, code, value);
  } catch {
    return { text: "", color: null };
  }
}

function numberTab(state) {
  const pane = el("div", { className: "fc-number" });
  const list = el("div", { className: "fc-cats", role: "listbox" });
  const opts = el("div", { className: "fc-opts" });
  const preview = el("div", { className: "fc-sample" });
  const info = classify(state.code);
  let cat = info.cat;
  const o = {
    decimals: info.decimals ?? 2,
    thousands: info.thousands ?? false,
    negative: info.negative ?? "minus",
    symbol: info.cat === "currency" ? info.symbol : numberLocale === "it" ? '"€" ' : "$",
    date: info.cat === "date" ? info.code : dateCodes()[0],
    time: info.cat === "time" ? info.code : TIME_CODES[0],
    custom: state.code || "General",
  };
  const code = () =>
    ({
      general: "General",
      number: numberCode({ ...o, symbol: "" }),
      currency: numberCode(o),
      date: o.date,
      time: o.time,
      percent: `0${o.decimals > 0 ? `.${"0".repeat(o.decimals)}` : ""}%`,
      scientific: `0${o.decimals > 0 ? `.${"0".repeat(o.decimals)}` : ""}E+00`,
      text: "@",
      custom: o.custom,
    })[cat];
  const refresh = async () => {
    const c = code();
    state.changed.number = c !== (state.code || "General") ? c : undefined;
    const s = await sample(c);
    preview.textContent = `${t("fc.sample")}: ${s.text || "—"}`;
    preview.dataset.color = s.color ?? "";
  };
  const decimalsField = () => {
    const n = el("input", { type: "number", min: 0, max: 30, value: o.decimals });
    n.addEventListener("input", () => {
      o.decimals = Math.max(0, Math.min(30, Number(n.value) || 0));
      refresh();
    });
    return labelled(t("fc.decimals"), n);
  };
  const codeList = (codes, key, value) => {
    const box = el("div", { className: "fc-list", role: "listbox" });
    codes.forEach(async (c) => {
      const b = el("button", { type: "button", className: "fc-item", textContent: c });
      b.dataset.code = c;
      b.setAttribute("aria-selected", String(c === o[key]));
      b.addEventListener("click", () => {
        o[key] = c;
        box.querySelectorAll(".fc-item").forEach((x) => x.setAttribute("aria-selected", String(x === b)));
        if (key === "custom") opts.querySelector(".fc-code").value = c;
        refresh();
      });
      box.append(b);
      if (value != null) {
        const s = await sample(c, value);
        if (s.text) b.textContent = s.text;
        b.title = c;
      }
    });
    return box;
  };
  const negatives = () => {
    const box = el("div", { className: "fc-list", role: "listbox" });
    const sym = cat === "currency" ? o.symbol : "";
    for (const neg of ["minus", "red", "red-minus", "parens"]) {
      const c = numberCode({ ...o, symbol: sym, negative: neg });
      const b = el("button", { type: "button", className: "fc-item" });
      b.setAttribute("aria-selected", String(o.negative === neg));
      b.addEventListener("click", () => {
        o.negative = neg;
        box.querySelectorAll(".fc-item").forEach((x) => x.setAttribute("aria-selected", String(x === b)));
        refresh();
      });
      sample(c, SAMPLE_NUMBER).then((s) => {
        b.textContent = s.text;
        if (s.color) b.classList.add("neg-red");
      });
      box.append(b);
    }
    return labelled(t("fc.negative"), box);
  };
  const showOptions = () => {
    opts.innerHTML = "";
    opts.append(el("p", { className: "fc-hint", textContent: t(`fc.cat.${cat}.hint`) }));
    if (cat === "number" || cat === "currency") {
      opts.append(decimalsField());
      if (cat === "number") {
        const th = check(t("fc.thousands"), o.thousands);
        th.box.addEventListener("change", () => {
          o.thousands = th.box.checked;
          showOptions();
        });
        opts.append(th.label);
      } else {
        const sym = select(SYMBOLS().map(([s, p]) => [p, s || t("fc.symbol.none")]), o.symbol);
        sym.addEventListener("change", () => {
          o.symbol = sym.value;
          showOptions();
        });
        opts.append(labelled(t("fc.symbol"), sym));
      }
      opts.append(negatives());
    } else if (cat === "percent" || cat === "scientific") {
      opts.append(decimalsField());
    } else if (cat === "date") {
      opts.append(codeList(dateCodes(), "date", SAMPLE_DATE));
    } else if (cat === "time") {
      opts.append(codeList(TIME_CODES, "time", SAMPLE_DATE));
    } else if (cat === "custom") {
      const input = el("input", { type: "text", className: "fc-code dialog-input", value: o.custom, spellcheck: false });
      input.addEventListener("input", () => {
        o.custom = input.value.trim() || "General";
        refresh();
      });
      opts.append(labelled(t("fc.code"), input), codeList(CUSTOM_CODES, "custom", null));
    }
    refresh();
  };
  for (const c of CATEGORIES) {
    const b = el("button", { type: "button", className: "fc-item", textContent: t(`fc.cat.${c}`) });
    b.setAttribute("aria-selected", String(c === cat));
    b.addEventListener("click", () => {
      if (c === "custom") o.custom = code();
      cat = c;
      list.querySelectorAll(".fc-item").forEach((x) => x.setAttribute("aria-selected", String(x === b)));
      showOptions();
    });
    list.append(b);
  }
  showOptions();
  pane.append(el("div", { className: "fc-cols" }, list, el("div", { className: "fc-right" }, preview, opts)));
  return pane;
}

/* ---------- alignment ---------- */

function alignmentTab(state) {
  const s = state.style;
  const ch = state.changed.style;
  const h = select(["general", "left", "center", "right", "justify"].map((v) => [v, t(`fc.h.${v}`)]), s.hAlign ?? "general");
  h.addEventListener("change", () => (ch.hAlign = h.value));
  const v = select(["top", "center", "bottom"].map((x) => [x, t(`fc.v.${x}`)]), s.vAlign ?? "bottom");
  v.addEventListener("change", () => (ch.vAlign = v.value));
  const indent = el("input", { type: "number", min: 0, max: 250, value: s.indent ?? 0 });
  indent.addEventListener("input", () => {
    ch.indent = Math.max(0, Math.min(250, Math.round(Number(indent.value) || 0)));
    if (ch.indent > 0 && !["left", "right"].includes(ch.hAlign ?? s.hAlign)) {
      ch.hAlign = "left";
      h.value = "left";
    }
  });
  const wrap = check(t("fc.wrap"), Boolean(s.wrap));
  wrap.box.addEventListener("change", () => (ch.wrap = wrap.box.checked));
  const merge = check(t("fc.merge"), state.merged);
  merge.box.addEventListener("change", () => (state.changed.merge = merge.box.checked === state.merged ? undefined : merge.box.checked));
  return el(
    "div",
    { className: "fc-grid" },
    el("h3", { textContent: t("fc.align.text") }),
    labelled(t("fc.h"), h),
    labelled(t("fc.v"), v),
    labelled(t("fc.indent"), indent),
    el("h3", { textContent: t("fc.align.control") }),
    wrap.label,
    merge.label,
  );
}

/* ---------- font ---------- */

function fontTab(state) {
  const s = state.style;
  const ch = state.changed.style;
  const def = getDefaultFont();
  const names = [...new Set([...FONT_NAMES, s.font ?? def[0]])].sort();
  const font = select(names.map((n) => [n, n]), s.font ?? def[0]);
  const styleOf = (b, i) => (b && i ? "bold_italic" : b ? "bold" : i ? "italic" : "regular");
  const fstyle = select(["regular", "italic", "bold", "bold_italic"].map((x) => [x, t(`fc.fs.${x}`)]), styleOf(s.bold, s.italic));
  const size = el("input", { type: "text", value: String(s.size ?? def[1]).replace(".", numberLocale === "it" ? "," : "."), className: "fc-size" });
  size.setAttribute("list", "fc-sizes");
  const sizes = el("datalist", { id: "fc-sizes" });
  for (const n of SIZES) sizes.append(new Option(String(n)));
  const underline = select([["none", t("fc.u.none")], ["single", t("fc.u.single")], ["double", t("fc.u.double")]], s.underline ?? "none");
  const strike = check(t("fmt.strike"), Boolean(s.strike));
  const auto = check(t("fc.color.auto"), !s.color);
  const color = el("input", { type: "color", value: `#${s.color ?? "000000"}` });
  const preview = el("div", { className: "fc-font-preview", textContent: "AaBbCcYyZz 123" });
  const show = () => {
    const bi = fstyle.value;
    Object.assign(preview.style, {
      fontFamily: fontStack(font.value),
      fontSize: `${Math.min(36, Number(size.value.replace(",", ".")) || 11)}pt`,
      fontWeight: bi.startsWith("bold") ? "700" : "400",
      fontStyle: bi.endsWith("italic") ? "italic" : "normal",
      textDecoration: [underline.value !== "none" ? "underline" : "", strike.box.checked ? "line-through" : ""].filter(Boolean).join(" ") || "none",
      textDecorationStyle: underline.value === "double" ? "double" : "solid",
      color: auto.box.checked ? "" : color.value,
    });
  };
  font.addEventListener("change", () => ((ch.font = font.value), show()));
  fstyle.addEventListener("change", () => {
    ch.bold = fstyle.value.startsWith("bold");
    ch.italic = fstyle.value.endsWith("italic");
    show();
  });
  size.addEventListener("input", () => {
    const n = Number(size.value.replace(",", "."));
    if (n >= 1 && n <= 409) ch.size = n;
    show();
  });
  underline.addEventListener("change", () => ((ch.underline = underline.value), show()));
  strike.box.addEventListener("change", () => ((ch.strike = strike.box.checked), show()));
  auto.box.addEventListener("change", () => ((ch.color = auto.box.checked ? null : color.value.slice(1).toUpperCase()), show()));
  color.addEventListener("input", () => {
    auto.box.checked = false;
    ch.color = color.value.slice(1).toUpperCase();
    show();
  });
  show();
  return el(
    "div",
    { className: "fc-grid" },
    labelled(t("fc.font"), font),
    labelled(t("fc.fstyle"), fstyle),
    labelled(t("fc.size"), size),
    sizes,
    labelled(t("fc.underline"), underline),
    labelled(t("fc.color"), el("span", { className: "fc-inline" }, color, auto.label)),
    strike.label,
    el("h3", { textContent: t("fc.preview") }),
    preview,
  );
}

/* ---------- borders ---------- */

const EDGE_CSS = { thin: "1px solid", medium: "2px solid", thick: "3px solid", dashed: "1px dashed", dotted: "1px dotted", hair: "1px dotted", double: "3px double" };

function borderTab(state) {
  const s = state.style;
  const multiRow = state.range.r2 > state.range.r1;
  const multiCol = state.range.c2 > state.range.c1;
  const toEdge = (e) => (e ? { style: e.style, color: e.color ?? null } : null);
  // What the preview shows: current edges of the active cell (outer) until changed
  const shown = { top: toEdge(s.borderTop), bottom: toEdge(s.borderBottom), left: toEdge(s.borderLeft), right: toEdge(s.borderRight), insideH: null, insideV: null };
  const changed = (state.changed.borders = {});
  let line = "thin";
  let color = null;
  const box = el("div", { className: "fc-border-box" });
  const cells = Array.from({ length: 4 }, () => el("div", { className: "fc-bcell", textContent: t("fc.text") }));
  box.append(...cells);
  box.classList.toggle("rows", multiRow);
  box.classList.toggle("cols", multiCol);
  const css = (e) => (e ? `${EDGE_CSS[e.style]} #${e.color ?? "000000"}` : "");
  const paint = () => {
    Object.assign(box.style, { borderTop: css(shown.top), borderBottom: css(shown.bottom), borderLeft: css(shown.left), borderRight: css(shown.right) });
    box.style.setProperty("--ih", shown.insideH ? css(shown.insideH) : "1px dashed transparent");
    box.style.setProperty("--iv", shown.insideV ? css(shown.insideV) : "1px dashed transparent");
    for (const [k, b] of Object.entries(buttons)) b.setAttribute("aria-pressed", String(Boolean(shown[k])));
  };
  const set = (k, e) => {
    shown[k] = e;
    changed[k] = e ?? { style: "none" };
  };
  const toggle = (k) => {
    const cur = shown[k];
    set(k, cur && cur.style === line && (cur.color ?? null) === color ? null : { style: line, color });
    paint();
  };
  const buttons = {};
  const edgeBtn = (k, enabled = true) => {
    const b = el("button", { type: "button", className: `fc-edge e-${k}`, title: t(`fc.edge.${k}`), disabled: !enabled });
    b.addEventListener("click", () => toggle(k));
    buttons[k] = b;
    return b;
  };
  const preset = (id, fn) => {
    const b = el("button", { type: "button", textContent: t(`fc.preset.${id}`) });
    b.addEventListener("click", () => {
      fn();
      paint();
    });
    return b;
  };
  const presets = el(
    "div",
    { className: "fc-presets" },
    preset("none", () => ["top", "bottom", "left", "right", "insideH", "insideV"].forEach((k) => set(k, null))),
    preset("outline", () => ["top", "bottom", "left", "right"].forEach((k) => set(k, { style: line, color }))),
    preset("inside", () => {
      if (multiRow) set("insideH", { style: line, color });
      if (multiCol) set("insideV", { style: line, color });
    }),
  );
  const lines = el("div", { className: "fc-lines", role: "listbox" });
  for (const l of LINES) {
    const b = el("button", { type: "button", className: "fc-line", title: t(`fc.line.${l}`) });
    b.append(el("span", { style: `border-top:${EDGE_CSS[l]} currentColor` }));
    b.setAttribute("aria-selected", String(l === line));
    b.addEventListener("click", () => {
      line = l;
      lines.querySelectorAll(".fc-line").forEach((x) => x.setAttribute("aria-selected", String(x === b)));
    });
    lines.append(b);
  }
  const colorIn = el("input", { type: "color", value: "#000000" });
  colorIn.addEventListener("input", () => (color = colorIn.value.slice(1).toUpperCase()));
  const edges = el(
    "div",
    { className: "fc-edges" },
    el("div", { className: "fc-edge-col" }, edgeBtn("top"), edgeBtn("insideH", multiRow), edgeBtn("bottom")),
    box,
    el("div", { className: "fc-edge-col" }, edgeBtn("left"), edgeBtn("insideV", multiCol), edgeBtn("right")),
  );
  paint();
  return el(
    "div",
    { className: "fc-borders" },
    el("div", {}, el("h3", { textContent: t("fc.line") }), lines, labelled(t("fc.color"), colorIn)),
    el("div", {}, el("h3", { textContent: t("fc.presets") }), presets, el("h3", { textContent: t("fc.edges") }), edges, el("p", { className: "fc-hint", textContent: t("fc.border.hint") })),
  );
}

/* ---------- fill ---------- */

function fillTab(state) {
  const ch = state.changed.style;
  const preview = el("div", { className: "fc-fill-preview" });
  const show = (hex) => (preview.style.background = hex ? `#${hex}` : "");
  const pick = (hex) => {
    ch.fill = hex;
    show(hex);
  };
  const none = el("button", { type: "button", className: "pal-auto", textContent: t("fc.fill.none") });
  none.addEventListener("click", () => pick(null));
  const grid = el("div", { className: "pal-grid" });
  const swatch = (hex) => {
    const b = el("button", { type: "button", className: "swatch", title: `#${hex}` });
    b.style.background = `#${hex}`;
    b.addEventListener("click", () => pick(hex));
    return b;
  };
  for (const amount of TINTS) for (const base of THEME) grid.append(swatch(tint(base, amount)));
  const std = el("div", { className: "pal-grid" });
  for (const hex of STANDARD) std.append(swatch(hex));
  const more = el("input", { type: "color", value: `#${state.style.fill ?? "FFFF00"}` });
  more.addEventListener("input", () => pick(more.value.slice(1).toUpperCase()));
  show(state.style.fill);
  return el(
    "div",
    { className: "fc-fill" },
    el("div", {}, none, el("div", { className: "pal-label", textContent: t("fmt.colors.theme") }), grid, el("div", { className: "pal-label", textContent: t("fmt.colors.standard") }), std, labelled(t("fmt.colors.more"), more)),
    el("div", {}, el("h3", { textContent: t("fc.preview") }), preview),
  );
}

/* ---------- the dialog ---------- */

const TABS = { number: numberTab, alignment: alignmentTab, font: fontTab, border: borderTab, fill: fillTab };

/** The spec the core applies: only what was changed. */
function specOf(state) {
  const spec = { style: {} };
  if (state.changed.number !== undefined) spec.numberFormat = state.changed.number;
  Object.assign(spec.style, state.changed.style);
  const b = state.changed.borders ?? {};
  if (Object.keys(b).length) spec.borders = b;
  if (state.changed.merge !== undefined) spec.merge = state.changed.merge;
  return spec;
}

async function apply(state, spec) {
  for (let discard = false; ; ) {
    try {
      const r = await backend.tableFormatCells(state.range, { ...spec, discard });
      applyUpdate(r.update);
      selectRange(...r.range);
      markEdited();
      return;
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
        if (button !== "ok") return;
        discard = true;
        continue;
      }
      setStatus(t("fc.error", { msg }), true);
      return;
    }
  }
}

/** Opens the dialog on the selection, at `tab` (default: the last one used). */
export async function openFormatCells(tab = null) {
  if (isEditing() || document.querySelector(".overlay")) return;
  const a = getActive();
  const range = getRange();
  const [style, code] = await Promise.all([backend.tableStyleOf(a.row, a.col).catch(() => ({})), backend.tableFormatOf(a.row, a.col).catch(() => "")]);
  const state = { range, style: style ?? {}, code, merged: Boolean(mergeAt(a.row, a.col)), changed: { style: {} } };
  let current = tab ?? lastTab;
  log.debug(`open at ${current}`);

  const overlay = el("div", { className: "overlay" });
  const box = el("section", { className: "card dialog fc-dialog" });
  box.setAttribute("role", "dialog");
  box.setAttribute("aria-modal", "true");
  const tabs = el("div", { className: "fc-tabs", role: "tablist" });
  const body = el("div", { className: "fc-body" });
  const panes = {};
  const show = (name) => {
    current = name;
    if (!panes[name]) panes[name] = TABS[name](state);
    body.replaceChildren(panes[name]);
    tabs.querySelectorAll(".fc-tab").forEach((b) => b.setAttribute("aria-selected", String(b.dataset.tab === name)));
  };
  for (const name of Object.keys(TABS)) {
    const b = el("button", { type: "button", className: "fc-tab", textContent: t(`fc.tab.${name}`) });
    b.dataset.tab = name;
    b.setAttribute("role", "tab");
    b.addEventListener("click", () => show(name));
    tabs.append(b);
  }
  const previous = document.activeElement;
  const close = () => {
    overlay.remove();
    document.removeEventListener("keydown", onKey, true);
    lastTab = current;
    previous?.focus?.();
    document.querySelector(".grid-wrap")?.focus();
  };
  const ok = el("button", { type: "button", className: "primary", textContent: t("btn.ok") });
  const cancel = el("button", { type: "button", textContent: t("btn.cancel") });
  const confirm = async () => {
    const spec = specOf(state);
    close();
    const empty = spec.numberFormat === undefined && !Object.keys(spec.style).length && !spec.borders && spec.merge === undefined;
    log.info(`format cells: ${empty ? "nothing changed" : JSON.stringify(spec)}`);
    if (!empty) await apply(state, spec);
  };
  ok.addEventListener("click", confirm);
  cancel.addEventListener("click", close);
  const onKey = (e) => {
    if (document.querySelector(".overlay") !== overlay) return; // a question on top
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      close();
    } else if (e.key === "Enter" && !(e.target instanceof HTMLButtonElement) && e.target.tagName !== "SELECT") {
      e.preventDefault();
      e.stopPropagation();
      confirm();
    } else {
      e.stopPropagation();
    }
  };
  box.append(el("h2", { textContent: t("fc.title") }), tabs, body, el("div", { className: "row" }, el("span", { className: "spacer" }), cancel, ok));
  overlay.append(box);
  overlay.addEventListener("mousedown", (e) => e.target === overlay && close());
  document.addEventListener("keydown", onKey, true);
  document.body.append(overlay);
  show(current);
  ok.focus();
}

export function initFormatCells(statusFn, localeCode) {
  setStatus = statusFn;
  numberLocale = localeCode === "it" ? "it" : "en";
}
