// Anacleth Table: conditional formatting (GRD-FMT-020…022, 026…028). Home › Styles ›
// Conditional formatting opens a menu: quick rules (greater than, text that contains,
// duplicates, top 10, above average…), New rule, Clear rules, Manage rules. The core keeps
// and evaluates the rules; this module only builds them and shows the dialogs.
import { formatAsTableButton } from "./tables.js";
import { backend } from "./bridge.js";
import { barSample, ICON_GROUPS, ICON_SETS, iconSvg, scaleSample } from "./cficons.js";
import { markEdited } from "./files.js";
import { closePop, popover, STANDARD } from "./format.js";
import { t } from "./i18n.js";
import { logger } from "./log.js";
import { applyUpdate, commitPending, getRange } from "./table.js";

const log = logger("condfmt");
let setStatus = () => {};
const focusGrid = () => document.querySelector(".grid-wrap")?.focus();

const el = (tag, props = {}, ...children) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...children);
  return e;
};
const select = (options, value) => {
  const s = el("select");
  for (const [v, label] of options) s.add(new Option(label, v));
  if (value != null) s.value = value;
  return s;
};
const input = (value = "", cls = "") => el("input", { type: "text", value, spellcheck: false, className: cls });
const colName = (n) => {
  let s = "";
  for (n += 1; n > 0; n = Math.floor((n - 1) / 26)) s = String.fromCharCode(65 + ((n - 1) % 26)) + s;
  return s;
};
const selectionText = () => {
  const g = getRange();
  const a = `$${colName(g.c1)}$${g.r1 + 1}`;
  return g.r1 === g.r2 && g.c1 === g.c2 ? a : `${a}:$${colName(g.c2)}$${g.r2 + 1}`;
};

/* ---------- formats ---------- */

// The reference's ready-made formats (colors only; names are ours)
const PRESETS = {
  lightRedDark: { fill: "FFC7CE", color: "9C0006" },
  yellowDark: { fill: "FFEB9C", color: "9C5700" },
  greenDark: { fill: "C6EFCE", color: "006100" },
  lightRed: { fill: "FFC7CE" },
  redText: { color: "9C0006" },
  redBorder: Object.fromEntries(["borderTop", "borderRight", "borderBottom", "borderLeft"].map((k) => [k, { style: "thin", color: "C00000" }])),
};

/* ---------- color scales, data bars, icon sets (GRD-FMT-023…025) ---------- */

const VISUAL = new Set(["colorScale", "dataBar", "iconSet"]);
const isVisual = (kind) => VISUAL.has(kind.type);
const cfvo = (type, value = "") => ({ type, value });

const BAR_COLORS = ["638EC6", "63C384", "FF555A", "FFB628", "008AEF", "D6007B"];
// Colors from the lowest to the highest value
const SCALES = {
  gyr: ["F8696B", "FFEB84", "63BE7B"], ryg: ["63BE7B", "FFEB84", "F8696B"],
  gwr: ["F8696B", "FCFCFF", "63BE7B"], rwg: ["63BE7B", "FCFCFF", "F8696B"],
  bwr: ["F8696B", "FCFCFF", "5A8AC6"], rwb: ["5A8AC6", "FCFCFF", "F8696B"],
  wr: ["FCFCFF", "F8696B"], rw: ["F8696B", "FCFCFF"],
  gw: ["FCFCFF", "63BE7B"], wg: ["63BE7B", "FCFCFF"],
  gy: ["FFEF9C", "63BE7B"], yg: ["63BE7B", "FFEF9C"],
};

const defaultBar = (color = "638EC6", gradient = true) => ({
  type: "dataBar", min: cfvo("autoMin"), max: cfvo("autoMax"), color, gradient, border: null, showValue: true,
  negativeColor: "FF0000", axis: "auto", direction: "context", minLength: 0, maxLength: 100,
});
const defaultScale = (colors) => ({
  type: "colorScale",
  points: colors.map((color, i) => ({ at: i === 0 ? cfvo("min") : i === colors.length - 1 ? cfvo("max") : cfvo("percentile", "50"), color })),
});
const standardSteps = (n) => Array.from({ length: n }, (_, i) => ({ at: cfvo("percent", String(Math.round((i * 100) / n))), gte: true }));
const defaultIcons = (set = "3TrafficLights1") => ({ type: "iconSet", set, steps: standardSteps(ICON_SETS[set].length), reverse: false, showValue: true });

/** A sample of a scale, bar or icon set (galleries, rules list). */
function visualSample(kind) {
  const span = el("span", { className: "cf-vsample" });
  if (kind.type === "colorScale") span.innerHTML = scaleSample(kind.points.map((p) => p.color));
  else if (kind.type === "dataBar") span.innerHTML = barSample(kind.color, kind.gradient);
  else {
    const n = ICON_SETS[kind.set]?.length ?? 0;
    span.innerHTML = Array.from({ length: n }, (_, i) => iconSvg(kind.set, kind.reverse ? n - 1 - i : i)).join("");
  }
  return span;
}

/** A small sample cell showing a format ("AaBbCcYyZz"). */
function preview(fmt) {
  const p = el("span", { className: "cf-preview", textContent: t("cf.sample") });
  const s = p.style;
  if (fmt.fill) s.background = `#${fmt.fill}`;
  if (fmt.color) s.color = `#${fmt.color}`;
  if (fmt.bold) s.fontWeight = "700";
  if (fmt.italic) s.fontStyle = "italic";
  s.textDecoration = [fmt.underline && fmt.underline !== "none" ? "underline" : "", fmt.strike ? "line-through" : ""].filter(Boolean).join(" ");
  if (fmt.underline === "double") s.textDecorationStyle = "double";
  const edge = (e) => (e ? `${e.style === "double" ? "3px double" : e.style === "thick" ? "3px solid" : e.style === "medium" ? "2px solid" : "1px solid"} #${e.color ?? "000000"}` : "");
  s.borderTop = edge(fmt.borderTop);
  s.borderRight = edge(fmt.borderRight);
  s.borderBottom = edge(fmt.borderBottom);
  s.borderLeft = edge(fmt.borderLeft);
  if (!Object.keys(fmt).length) p.textContent = t("cf.noformat");
  return p;
}

/* ---------- dialogs ---------- */

/** A dialog on a card; resolves with the id of the button pressed ("cancel" on Esc).
 *  `onButton(id)` may return false to keep the dialog open (invalid input). */
function modal({ title, body, buttons, wide = false, onButton = () => true }) {
  return new Promise((resolve) => {
    const overlay = el("div", { className: "overlay" });
    const box = el("section", { className: `card dialog cf-dialog${wide ? " wide" : ""}` });
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-modal", "true");
    box.append(el("h2", { textContent: title }), body);
    const row = el("div", { className: "row" }, el("span", { className: "spacer" }));
    const previous = document.activeElement;
    let primary = null;
    const close = (id) => {
      overlay.remove();
      document.removeEventListener("keydown", onKey, true);
      previous?.focus?.();
      resolve(id);
    };
    const press = async (id) => {
      if (id === "cancel" || (await onButton(id)) !== false) close(id);
    };
    const onKey = (e) => {
      const open = document.querySelectorAll(".overlay");
      if (open[open.length - 1] !== overlay) return; // a dialog opened over this one
      if (e.key === "Escape") {
        e.preventDefault();
        e.stopPropagation();
        close("cancel");
      } else if (e.key === "Enter" && primary && e.target.tagName !== "TEXTAREA" && e.target.tagName !== "BUTTON") {
        e.preventDefault();
        e.stopPropagation();
        press(primary);
      } else {
        e.stopPropagation();
      }
    };
    for (const b of buttons) {
      const btn = el("button", { textContent: b.label });
      if (b.primary) {
        btn.className = "primary";
        primary = b.id;
      }
      btn.addEventListener("click", () => press(b.id));
      row.append(btn);
    }
    box.append(row);
    overlay.append(box);
    document.addEventListener("keydown", onKey, true);
    document.body.append(overlay);
    (box.querySelector("input, select") ?? row.querySelector(".primary"))?.focus();
  });
}

const okCancel = () => [
  { id: "cancel", label: t("btn.cancel") },
  { id: "ok", label: t("btn.ok"), primary: true },
];

/** A color choice: "none" plus the standard colors and a picker. Returns {el, get()}. */
function colorField(value) {
  let current = value ?? null;
  const wrap = el("span", { className: "cf-colors" });
  const none = el("button", { type: "button", className: "cf-none", textContent: t("cf.fmt.none") });
  const custom = el("input", { type: "color", value: `#${value ?? "4472C4"}`, title: t("fmt.colors.more") });
  const refresh = () => {
    wrap.querySelectorAll(".swatch").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.hex === current)));
    none.setAttribute("aria-pressed", String(current == null));
  };
  none.addEventListener("click", () => {
    current = null;
    refresh();
  });
  wrap.append(none);
  for (const hex of [...STANDARD, "9C0006", "9C5700", "006100", "FFC7CE", "FFEB9C", "C6EFCE"]) {
    const b = el("button", { type: "button", className: "swatch", title: `#${hex}` });
    b.dataset.hex = hex;
    b.style.background = `#${hex}`;
    b.addEventListener("click", () => {
      current = hex;
      refresh();
    });
    wrap.append(b);
  }
  custom.addEventListener("input", () => {
    current = custom.value.slice(1).toUpperCase();
    refresh();
  });
  wrap.append(custom);
  refresh();
  return { el: wrap, get: () => current };
}

/** The format of a rule: font style and color, fill, border, number format. */
async function formatDialog(fmt) {
  const tri = (v) => select([["", t("cf.fmt.keep")], ["1", t("cf.fmt.yes")], ["0", t("cf.fmt.no")]], v == null ? "" : v ? "1" : "0");
  const bold = tri(fmt.bold);
  const italic = tri(fmt.italic);
  const strike = tri(fmt.strike);
  const underline = select([["", t("cf.fmt.keep")], ["single", t("cf.fmt.single")], ["double", t("cf.fmt.double")], ["none", t("cf.fmt.no")]], fmt.underline ?? "");
  const color = colorField(fmt.color);
  const fill = colorField(fmt.fill);
  const edges = ["borderTop", "borderRight", "borderBottom", "borderLeft"];
  const hasBorder = edges.some((k) => fmt[k]);
  const border = select([["", t("cf.fmt.none")], ["thin", t("cf.border.thin")], ["medium", t("cf.border.medium")], ["dashed", t("cf.border.dashed")], ["double", t("cf.border.double")]], hasBorder ? (fmt.borderTop ?? fmt.borderBottom ?? fmt.borderLeft ?? fmt.borderRight).style : "");
  const borderColor = colorField(edges.map((k) => fmt[k]?.color).find(Boolean) ?? "000000");
  const number = input(fmt.numberFormat ?? "", "cf-code");
  const sample = el("div", { className: "cf-sample-box" });
  const read = () => {
    const out = {};
    const flag = (s) => (s.value === "" ? undefined : s.value === "1");
    const set = (k, v) => v != null && (out[k] = v);
    set("bold", flag(bold));
    set("italic", flag(italic));
    set("strike", flag(strike));
    set("underline", underline.value || null);
    set("color", color.get());
    set("fill", fill.get());
    if (border.value) for (const k of edges) out[k] = { style: border.value, color: borderColor.get() ?? "000000" };
    set("numberFormat", number.value.trim() || null);
    return out;
  };
  const refresh = () => sample.replaceChildren(preview(read()));
  const row = (label, control) => el("label", { className: "fc-field" }, el("span", { textContent: label }), control);
  const body = el(
    "div",
    { className: "cf-format" },
    el("div", { className: "fc-inline" }, row(t("cf.fmt.bold"), bold), row(t("cf.fmt.italic"), italic)),
    el("div", { className: "fc-inline" }, row(t("cf.fmt.underline"), underline), row(t("cf.fmt.strike"), strike)),
    row(t("cf.fmt.color"), color.el),
    row(t("cf.fmt.fill"), fill.el),
    el("div", { className: "fc-inline" }, row(t("cf.fmt.border"), border)),
    row(t("cf.fmt.bordercolor"), borderColor.el),
    row(t("cf.fmt.number"), number),
    el("p", { className: "fc-hint", textContent: t("cf.fmt.hint") }),
    sample,
  );
  body.addEventListener("input", refresh);
  body.addEventListener("change", refresh);
  body.addEventListener("click", () => setTimeout(refresh));
  refresh();
  const button = await modal({
    title: t("cf.fmt.title"),
    body,
    buttons: [{ id: "clear", label: t("cf.fmt.clear") }, ...okCancel()],
  });
  if (button === "clear") return {};
  return button === "ok" ? read() : null;
}

/** A format choice: the ready-made ones, or a custom format. Returns {el, get()}. */
function presetField(initial = "lightRedDark") {
  let custom = null;
  const s = select([...Object.keys(PRESETS).map((k) => [k, t(`cf.preset.${k}`)]), ["custom", t("cf.preset.custom")]], initial);
  const shown = el("span");
  const refresh = () => shown.replaceChildren(preview(s.value === "custom" ? custom ?? {} : PRESETS[s.value]));
  s.addEventListener("change", async () => {
    if (s.value === "custom") {
      const f = await formatDialog(custom ?? {});
      if (f) custom = f;
      else if (!custom) s.value = initial;
    }
    refresh();
  });
  refresh();
  return { el: el("span", { className: "cf-inline" }, s, shown), get: () => (s.value === "custom" ? custom ?? {} : { ...PRESETS[s.value] }) };
}

/** Sends a new rule (it goes to the top of the list). */
async function addRule(view) {
  try {
    applyUpdate(await backend.tableCfSet([view], false));
    markEdited();
    setStatus(t("cf.added"));
    log.debug("rule added", { type: view.kind.type, applies: view.applies });
    return true;
  } catch (e) {
    showError(e);
    return false;
  }
}

function showError(e) {
  const code = String(e);
  const msg = t(`cf.err.${code}`);
  setStatus(msg === `cf.err.${code}` ? code : msg, true);
}

/* ---------- quick rules (Highlight cells, Top/bottom) ---------- */

const QUICK = {
  greaterThan: { op: "greaterThan", values: 1 },
  lessThan: { op: "lessThan", values: 1 },
  between: { op: "between", values: 2 },
  equal: { op: "equal", values: 1 },
  textContains: { text: true },
  dateOccurring: { date: true },
  duplicates: { dup: true },
  top: { top: true, bottom: false, percent: false },
  topPercent: { top: true, bottom: false, percent: true },
  bottom: { top: true, bottom: true, percent: false },
  bottomPercent: { top: true, bottom: true, percent: true },
  above: { avg: true, above: true },
  below: { avg: true, above: false },
};

async function quickRule(name) {
  if (!(await commitPending())) return;
  const q = QUICK[name];
  const fmt = presetField();
  const fields = [];
  let kind;
  if (q.op) {
    const a = input();
    const b = input();
    fields.push(a);
    if (q.values === 2) fields.push(el("span", { textContent: t("cf.and") }), b);
    kind = () => ({ type: "cellIs", op: q.op, f1: a.value, f2: q.values === 2 ? b.value : null });
  } else if (q.text) {
    const a = input();
    fields.push(a);
    kind = () => ({ type: "text", op: "contains", text: a.value });
  } else if (q.date) {
    const p = select(PERIODS.map((x) => [x, t(`cf.period.${x}`)]), "yesterday");
    fields.push(p);
    kind = () => ({ type: "timePeriod", period: p.value });
  } else if (q.dup) {
    const d = select([["dup", t("cf.dup.dup")], ["unique", t("cf.dup.unique")]], "dup");
    fields.push(d);
    kind = () => ({ type: "duplicate", unique: d.value === "unique" });
  } else if (q.top) {
    const n = el("input", { type: "number", min: 1, max: q.percent ? 100 : 1000, value: 10 });
    fields.push(n);
    if (q.percent) fields.push(el("span", { textContent: "%" }));
    kind = () => ({ type: "top", rank: Number(n.value) || 0, percent: q.percent, bottom: q.bottom });
  } else {
    kind = () => ({ type: "average", above: q.above, equal: false, stdDev: 0 });
  }
  const body = el(
    "div",
    { className: "cf-quick" },
    el("p", { textContent: t(`cf.quick.${name}.text`) }),
    el("div", { className: "cf-inline" }, ...fields, el("span", { textContent: t("cf.with") }), fmt.el),
  );
  await modal({
    title: t(`cf.quick.${name}`),
    body,
    buttons: okCancel(),
    onButton: (id) => id !== "ok" || addRule({ kind: kind(), format: fmt.get(), applies: selectionText(), stop: false }),
  });
  focusGrid();
}

/* ---------- New / Edit rule ---------- */

const PERIODS = ["yesterday", "today", "tomorrow", "last7Days", "lastWeek", "thisWeek", "nextWeek", "lastMonth", "thisMonth", "nextMonth"];
const CELL_OPS = ["between", "notBetween", "equal", "notEqual", "greaterThan", "lessThan", "greaterThanOrEqual", "lessThanOrEqual"];
const TEXT_OPS = ["contains", "notContains", "beginsWith", "endsWith"];
const RULE_TYPES = ["values", "cell", "top", "average", "duplicate", "formula"];
const AVERAGE_CHOICES = [
  ["above", true, false, 0], ["below", false, false, 0], ["aboveEq", true, true, 0], ["belowEq", false, true, 0],
  ["above1", true, false, 1], ["below1", false, false, 1], ["above2", true, false, 2], ["below2", false, false, 2],
  ["above3", true, false, 3], ["below3", false, false, 3],
];

function ruleGroup(kind) {
  switch (kind.type) {
    case "colorScale":
    case "dataBar":
    case "iconSet":
      return "values";
    case "top": return "top";
    case "average": return "average";
    case "duplicate": return "duplicate";
    case "expression": return "formula";
    default: return "cell";
  }
}

/** A color field (the system picker). Returns {el, get()}: hex without "#". */
function colorPick(hex) {
  const c = el("input", { type: "color", value: `#${hex ?? "000000"}`, className: "cf-color" });
  return { el: c, get: () => c.value.slice(1).toUpperCase() };
}

/** A threshold: type and, when it takes one, a number or formula. Returns {el, get()}. */
function cfvoField(value, types) {
  const type = select(types.map((x) => [x, t(`cf.cfvo.${x}`)]), types.includes(value.type) ? value.type : types[0]);
  const v = input(value.value ?? "", "cf-cfvo-value");
  const needs = () => ["num", "percent", "percentile", "formula"].includes(type.value);
  const sync = () => (v.style.visibility = needs() ? "" : "hidden");
  type.addEventListener("change", () => {
    if (needs() && !v.value) v.value = type.value === "formula" ? "=" : type.value === "num" ? "0" : "50";
    sync();
  });
  sync();
  return { el: el("span", { className: "cf-inline" }, type, v), get: () => ({ type: type.value, value: needs() ? v.value : "" }) };
}

const row2 = (label, ...controls) => el("div", { className: "cf-vrow" }, el("span", { className: "cf-vlabel", textContent: label }), el("span", { className: "cf-inline" }, ...controls));

/** Fields of "Format all cells based on their values": scales, bars, icons. Returns
 *  {nodes, read()} for the dialog. */
function valuesFields(k) {
  const styleOf = (x) => (x.type === "colorScale" ? (x.points.length === 3 ? "scale3" : "scale2") : x.type === "dataBar" ? "bar" : x.type === "iconSet" ? "icons" : "scale2");
  const style = select(["scale2", "scale3", "bar", "icons"].map((x) => [x, t(`cf.v.${x}`)]), styleOf(k));
  const area = el("div", { className: "cf-values" });
  let read = () => k;
  const SCALE_TYPES = ["min", "num", "percent", "percentile", "formula", "max"];
  const build = {
    scale(n) {
      const base = k.type === "colorScale" ? k.points : null;
      const pts = n === 3
        ? (base?.length === 3 ? base : defaultScale(SCALES.gyr).points.map((p, i) => (base && i !== 1 ? base[i === 0 ? 0 : base.length - 1] : p)))
        : (base?.length === 2 ? base : base ? [base[0], base[base.length - 1]] : defaultScale(["F8696B", "63BE7B"]).points);
      const names = n === 3 ? ["min", "mid", "max"] : ["min", "max"];
      const fields = pts.map((p) => ({ at: cfvoField(p.at, SCALE_TYPES), color: colorPick(p.color) }));
      read = () => ({ type: "colorScale", points: fields.map((f) => ({ at: f.at.get(), color: f.color.get() })) });
      return fields.map((f, i) => row2(t(`cf.v.${names[i]}`), f.at.el, f.color.el));
    },
    bar() {
      const b = k.type === "dataBar" ? k : defaultBar();
      const min = cfvoField(b.min, ["autoMin", "min", "num", "percent", "percentile", "formula"]);
      const max = cfvoField(b.max, ["autoMax", "max", "num", "percent", "percentile", "formula"]);
      const color = colorPick(b.color);
      const fill = select([["1", t("cf.bar.gradient")], ["0", t("cf.bar.solid")]], b.gradient ? "1" : "0");
      const border = select([["0", t("cf.bar.noborder")], ["1", t("cf.bar.border")]], b.border ? "1" : "0");
      const borderColor = colorPick(b.border ?? b.color);
      const neg = select([["1", t("cf.bar.negcolor")], ["0", t("cf.bar.negsame")]], b.negativeColor ? "1" : "0");
      const negColor = colorPick(b.negativeColor ?? "FF0000");
      const axis = select(["auto", "middle", "none"].map((x) => [x, t(`cf.bar.axis.${x}`)]), b.axis);
      const dir = select(["context", "leftToRight", "rightToLeft"].map((x) => [x, t(`cf.bar.dir.${x}`)]), b.direction);
      const only = el("input", { type: "checkbox", checked: !b.showValue });
      const minL = el("input", { type: "number", min: 0, max: 100, value: b.minLength, className: "cf-num" });
      const maxL = el("input", { type: "number", min: 0, max: 100, value: b.maxLength, className: "cf-num" });
      const sync = () => {
        borderColor.el.style.visibility = border.value === "1" ? "" : "hidden";
        negColor.el.style.visibility = neg.value === "1" ? "" : "hidden";
      };
      border.addEventListener("change", sync);
      neg.addEventListener("change", sync);
      sync();
      read = () => ({
        type: "dataBar", min: min.get(), max: max.get(), color: color.get(), gradient: fill.value === "1",
        border: border.value === "1" ? borderColor.get() : null, showValue: !only.checked,
        negativeColor: neg.value === "1" ? negColor.get() : null, axis: axis.value, direction: dir.value,
        minLength: Math.round(Number(minL.value) || 0), maxLength: Math.round(Number(maxL.value) || 0),
      });
      return [
        row2(t("cf.v.min"), min.el),
        row2(t("cf.v.max"), max.el),
        row2(t("cf.bar.color"), color.el, fill),
        row2(t("cf.bar.borderlabel"), border, borderColor.el),
        row2(t("cf.bar.negative"), neg, negColor.el),
        row2(t("cf.bar.axis"), axis),
        row2(t("cf.bar.direction"), dir),
        row2(t("cf.bar.length"), minL, el("span", { textContent: "–" }), maxL, el("span", { textContent: "%" })),
        el("label", { className: "check" }, only, t("cf.bar.only")),
      ];
    },
    icons() {
      let st = k.type === "iconSet" ? structuredClone(k) : defaultIcons();
      const box = el("div");
      const render = () => {
        const set = select(Object.keys(ICON_SETS).map((x) => [x, t(`cf.set.${x}`)]), st.set);
        const shown = visualSample(st);
        set.addEventListener("change", () => {
          st = { ...st, set: set.value };
          if (st.steps.length !== ICON_SETS[set.value].length) st.steps = standardSteps(ICON_SETS[set.value].length);
          render();
        });
        const reverse = el("input", { type: "checkbox", checked: st.reverse });
        reverse.addEventListener("change", () => {
          st.reverse = reverse.checked;
          render();
        });
        const only = el("input", { type: "checkbox", checked: !st.showValue });
        only.addEventListener("change", () => (st.showValue = !only.checked));
        const n = st.steps.length;
        const icon = (i) => el("span", { className: "cf-vsample", innerHTML: iconSvg(st.set, st.reverse ? n - 1 - i : i) });
        const rows = [];
        // From the highest icon down, as the reference lists them
        for (let i = n - 1; i >= 1; i--) {
          const step = st.steps[i];
          const op = select([["1", "≥"], ["0", ">"]], step.gte ? "1" : "0");
          op.addEventListener("change", () => (step.gte = op.value === "1"));
          const f = cfvoField(step.at, ["num", "percent", "percentile", "formula"]);
          f.el.addEventListener("change", () => (step.at = f.get()));
          f.el.addEventListener("input", () => (step.at = f.get()));
          rows.push(row2("", icon(i), el("span", { textContent: t("cf.icons.when") }), op, f.el));
        }
        rows.push(row2("", icon(0), el("span", { textContent: t("cf.icons.else") })));
        box.replaceChildren(
          row2(t("cf.icons.set"), set, shown),
          el("div", { className: "cf-inline" }, el("label", { className: "check" }, reverse, t("cf.icons.reverse")), el("label", { className: "check" }, only, t("cf.icons.only"))),
          ...rows,
        );
      };
      render();
      read = () => ({ ...st, steps: st.steps.map((x) => ({ at: { ...x.at }, gte: x.gte })) });
      return [box];
    },
  };
  const show = () => {
    const v = style.value;
    area.replaceChildren(...(v === "bar" ? build.bar() : v === "icons" ? build.icons() : build.scale(v === "scale3" ? 3 : 2)));
  };
  style.addEventListener("change", show);
  show();
  return { nodes: [el("p", { textContent: t("cf.desc.values") }), row2(t("cf.v.style"), style), area], read: () => read() };
}

/** The New / Edit Formatting Rule dialog. Resolves with the rule (interface form) or null. */
async function ruleDialog(rule, isNew = !rule) {
  const r = rule ?? { kind: { type: "cellIs", op: "greaterThan", f1: "", f2: null }, format: {}, applies: selectionText(), stop: false };
  let format = { ...r.format };
  const k = r.kind;
  const types = el("div", { className: "fc-list cf-types" });
  const desc = el("div", { className: "cf-desc" });
  let group = ruleGroup(k);
  let readKind = () => k;

  // Each type's fields, filled with the rule's values when it is of that type
  const build = {
    values() {
      const v = valuesFields(k);
      readKind = v.read;
      return v.nodes;
    },
    cell() {
      const what = select(
        [["cellIs", t("cf.what.value")], ["text", t("cf.what.text")], ["timePeriod", t("cf.what.date")], ["blanks", t("cf.what.blanks")], ["noBlanks", t("cf.what.noblanks")], ["errors", t("cf.what.errors")], ["noErrors", t("cf.what.noerrors")]],
        k.type === "blanks" ? (k.not ? "noBlanks" : "blanks") : k.type === "errors" ? (k.not ? "noErrors" : "errors") : ["cellIs", "text", "timePeriod"].includes(k.type) ? k.type : "cellIs",
      );
      const op = select(CELL_OPS.map((o) => [o, t(`cf.op.${o}`)]), k.type === "cellIs" ? k.op : "between");
      const a = input(k.type === "cellIs" ? k.f1 : "");
      const b = input(k.type === "cellIs" ? k.f2 ?? "" : "");
      const and = el("span", { textContent: t("cf.and") });
      const top = select(TEXT_OPS.map((o) => [o, t(`cf.textop.${o}`)]), k.type === "text" ? k.op : "contains");
      const text = input(k.type === "text" ? k.text : "");
      const period = select(PERIODS.map((p) => [p, t(`cf.period.${p}`)]), k.type === "timePeriod" ? k.period : "yesterday");
      const line = el("div", { className: "cf-inline" });
      const layout = () => {
        const w = what.value;
        const two = op.value.includes("etween");
        line.replaceChildren(what, ...(w === "cellIs" ? [op, a, ...(two ? [and, b] : [])] : w === "text" ? [top, text] : w === "timePeriod" ? [period] : []));
      };
      what.addEventListener("change", layout);
      op.addEventListener("change", layout);
      layout();
      readKind = () => {
        switch (what.value) {
          case "cellIs": return { type: "cellIs", op: op.value, f1: a.value, f2: op.value.includes("etween") ? b.value : null };
          case "text": return { type: "text", op: top.value, text: text.value };
          case "timePeriod": return { type: "timePeriod", period: period.value };
          case "blanks": return { type: "blanks", not: false };
          case "noBlanks": return { type: "blanks", not: true };
          case "errors": return { type: "errors", not: false };
          default: return { type: "errors", not: true };
        }
      };
      return [el("p", { textContent: t("cf.desc.cell") }), line];
    },
    top() {
      const dir = select([["top", t("cf.top.top")], ["bottom", t("cf.top.bottom")]], k.type === "top" && k.bottom ? "bottom" : "top");
      const n = el("input", { type: "number", min: 1, max: 1000, value: k.type === "top" ? k.rank : 10 });
      const pct = el("input", { type: "checkbox", checked: k.type === "top" && k.percent });
      readKind = () => ({ type: "top", rank: Number(n.value) || 0, percent: pct.checked, bottom: dir.value === "bottom" });
      return [el("p", { textContent: t("cf.desc.top") }), el("div", { className: "cf-inline" }, dir, n, el("label", { className: "check" }, pct, t("cf.top.percent")))];
    },
    average() {
      const cur = k.type === "average" ? AVERAGE_CHOICES.find((c) => c[1] === k.above && c[2] === k.equal && c[3] === k.stdDev)?.[0] : "above";
      const s = select(AVERAGE_CHOICES.map((c) => [c[0], t(`cf.avg.${c[0]}`)]), cur ?? "above");
      readKind = () => {
        const c = AVERAGE_CHOICES.find((x) => x[0] === s.value);
        return { type: "average", above: c[1], equal: c[2], stdDev: c[3] };
      };
      return [el("p", { textContent: t("cf.desc.average") }), el("div", { className: "cf-inline" }, s, el("span", { textContent: t("cf.avg.range") }))];
    },
    duplicate() {
      const s = select([["dup", t("cf.dup.dup")], ["unique", t("cf.dup.unique")]], k.type === "duplicate" && k.unique ? "unique" : "dup");
      readKind = () => ({ type: "duplicate", unique: s.value === "unique" });
      return [el("p", { textContent: t("cf.desc.duplicate") }), el("div", { className: "cf-inline" }, s, el("span", { textContent: t("cf.dup.range") }))];
    },
    formula() {
      const f = input(k.type === "expression" ? k.formula : "=", "cf-code");
      readKind = () => ({ type: "expression", formula: f.value });
      return [el("p", { textContent: t("cf.desc.formula") }), f, el("p", { className: "fc-hint", textContent: t("cf.formula.hint") })];
    },
  };
  let formatRow = null;
  const showGroup = () => {
    types.querySelectorAll(".fc-item").forEach((b) => b.setAttribute("aria-selected", String(b.dataset.g === group)));
    desc.replaceChildren(...build[group]());
    // Scales, bars and icons have no format of their own
    if (formatRow) formatRow.style.display = group === "values" ? "none" : "";
  };
  for (const g of RULE_TYPES) {
    const b = el("button", { type: "button", className: "fc-item", textContent: t(`cf.type.${g}`) });
    b.dataset.g = g;
    b.addEventListener("click", () => {
      group = g;
      showGroup();
    });
    types.append(b);
  }
  showGroup();
  const shown = el("span", { className: "cf-inline" });
  const showFormat = () => shown.replaceChildren(preview(format));
  const fmtButton = el("button", { type: "button", textContent: t("cf.formatbtn") });
  fmtButton.addEventListener("click", async () => {
    const f = await formatDialog(format);
    if (f) {
      format = f;
      showFormat();
    }
  });
  showFormat();
  formatRow = el("div", { className: "cf-inline cf-format-row" }, el("span", { textContent: t("cf.preview") }), shown, fmtButton);
  formatRow.style.display = group === "values" ? "none" : "";
  const body = el("div", { className: "cf-rule" }, el("h3", { textContent: t("cf.rule.type") }), types, el("h3", { textContent: t("cf.rule.desc") }), desc, formatRow);
  let result = null;
  const button = await modal({
    title: t(isNew ? "cf.new.title" : "cf.edit.title"),
    body,
    wide: true,
    buttons: okCancel(),
    onButton: (id) => {
      if (id !== "ok") return true;
      const kind = readKind();
      if (kind.type === "top" && !(kind.rank >= 1)) {
        showError("RANK");
        return false;
      }
      result = { ...r, kind, format: isVisual(kind) ? {} : format, stop: isVisual(kind) ? false : r.stop };
      return true;
    },
  });
  return button === "ok" ? result : null;
}

async function newRule(kind = null) {
  if (!(await commitPending())) return;
  const r = await ruleDialog(kind ? { kind, format: {}, applies: selectionText(), stop: false } : null, true);
  if (r) await addRule(r);
  focusGrid();
}

/* ---------- describing rules (Manager) ---------- */

function describe(k) {
  switch (k.type) {
    case "cellIs":
      return t(`cf.d.cell.${k.op}`, { a: k.f1, b: k.f2 ?? "" });
    case "text":
      return t(`cf.d.text.${k.op}`, { text: k.text });
    case "timePeriod":
      return t("cf.d.date", { period: t(`cf.period.${k.period}`).toLowerCase() });
    case "duplicate":
      return t(k.unique ? "cf.d.unique" : "cf.d.dup");
    case "blanks":
      return t(k.not ? "cf.d.noblanks" : "cf.d.blanks");
    case "errors":
      return t(k.not ? "cf.d.noerrors" : "cf.d.errors");
    case "top":
      return t(k.bottom ? "cf.d.bottom" : "cf.d.top", { n: `${k.rank}${k.percent ? "%" : ""}` });
    case "average": {
      const c = AVERAGE_CHOICES.find((x) => x[1] === k.above && x[2] === k.equal && x[3] === k.stdDev);
      return t(`cf.avg.${c?.[0] ?? "above"}`);
    }
    case "expression":
      return t("cf.d.formula", { f: k.formula });
    case "colorScale":
      return t("cf.d.scale", { n: k.points.length });
    case "dataBar":
      return t("cf.d.bar");
    case "iconSet":
      return t("cf.d.icons");
    default:
      return k.type;
  }
}

/* ---------- Rules Manager (GRD-FMT-027) ---------- */

async function manager() {
  if (!(await commitPending())) return;
  const g = getRange();
  let data;
  try {
    data = await backend.tableCfRules(g);
  } catch (e) {
    showError(e);
    return;
  }
  // Working copy; OK or Apply sends the whole list
  let rules = data.rules.map((r, i) => ({ ...r, inSel: data.inSelection[i] }));
  let current = 0;
  const scope = select([["selection", t("cf.mgr.selection")], ["sheet", t("cf.mgr.sheet")]], "selection");
  const list = el("div", { className: "cf-list" });
  const visible = () => rules.map((r, i) => [r, i]).filter(([r]) => scope.value === "sheet" || r.inSel);
  const render = () => {
    list.replaceChildren(el("div", { className: "cf-row head" }, ...["cf.mgr.rule", "cf.mgr.format", "cf.mgr.applies", "cf.mgr.stop"].map((k) => el("span", { textContent: t(k) }))));
    const shown = visible();
    if (!shown.some(([, i]) => i === current)) current = shown[0]?.[1] ?? -1;
    for (const [r, i] of shown) {
      const applies = input(r.applies, "cf-applies");
      applies.addEventListener("change", () => (r.applies = applies.value));
      // Scales, bars and icons never stop the rules below (as in the reference)
      const stop = el("input", { type: "checkbox", checked: r.stop, disabled: isVisual(r.kind) });
      stop.addEventListener("change", () => (r.stop = stop.checked));
      const sample = isVisual(r.kind) ? visualSample(r.kind) : preview(r.format);
      const row = el("div", { className: "cf-row" }, el("span", { className: "cf-desc-text", textContent: describe(r.kind), title: describe(r.kind) }), sample, applies, el("span", {}, stop));
      row.setAttribute("aria-selected", String(i === current));
      row.addEventListener("mousedown", () => {
        current = i;
        list.querySelectorAll(".cf-row").forEach((x) => x.setAttribute("aria-selected", String(x === row)));
      });
      row.addEventListener("dblclick", (e) => e.target.tagName !== "INPUT" && edit());
      list.append(row);
    }
    if (!shown.length) list.append(el("p", { className: "fc-hint", textContent: t("cf.mgr.empty") }));
  };
  const edit = async () => {
    if (current < 0) return;
    const r = await ruleDialog(rules[current]);
    if (r) {
      rules[current] = { ...r, inSel: rules[current].inSel };
      render();
    }
  };
  const tool = (key, fn) => {
    const b = el("button", { type: "button", textContent: t(key) });
    b.addEventListener("click", fn);
    return b;
  };
  const move = (d) => {
    const j = current + d;
    if (current < 0 || j < 0 || j >= rules.length) return;
    [rules[current], rules[j]] = [rules[j], rules[current]];
    current = j;
    render();
  };
  const toolbar = el(
    "div",
    { className: "cf-tools" },
    tool("cf.mgr.new", async () => {
      const r = await ruleDialog(null);
      if (r) {
        rules.unshift({ ...r, inSel: true });
        current = 0;
        render();
      }
    }),
    tool("cf.mgr.edit", edit),
    tool("cf.mgr.delete", () => {
      if (current < 0) return;
      rules.splice(current, 1);
      render();
    }),
    tool("cf.mgr.duplicate", () => {
      if (current < 0) return;
      rules.splice(current, 0, structuredClone(rules[current]));
      render();
    }),
    tool("cf.mgr.up", () => move(-1)),
    tool("cf.mgr.down", () => move(1)),
  );
  scope.addEventListener("change", render);
  render();
  const send = async () => {
    try {
      applyUpdate(await backend.tableCfSet(rules.map(({ inSel, ...r }) => r), true));
      markEdited();
      return true;
    } catch (e) {
      showError(e);
      return false;
    }
  };
  const body = el("div", { className: "cf-manager" }, el("label", { className: "fc-field" }, el("span", { textContent: t("cf.mgr.show") }), scope), toolbar, list, el("p", { className: "fc-hint", textContent: t("cf.mgr.hint") }));
  const button = await modal({
    title: t("cf.mgr.title"),
    body,
    wide: true,
    buttons: [{ id: "apply", label: t("cf.mgr.apply") }, ...okCancel()],
    onButton: async (id) => {
      if (id === "apply") {
        await send();
        return false; // stays open
      }
      return id !== "ok" || send();
    },
  });
  if (button === "ok") setStatus(t("cf.managed"));
  focusGrid();
}

/* ---------- Clear rules (GRD-FMT-028) ---------- */

async function clearRules(all) {
  if (!(await commitPending())) return;
  try {
    applyUpdate(await backend.tableCfClear(getRange(), all));
    markEdited();
    setStatus(t(all ? "cf.cleared.sheet" : "cf.cleared.sel"));
  } catch (e) {
    if (String(e) === "NOTHING") setStatus(t("cf.cleared.none"));
    else showError(e);
  }
  focusGrid();
}

/* ---------- galleries: data bars, color scales, icon sets ---------- */

/** Adds a scale, bar or icon set on the selection, straight from a gallery. */
async function quickVisual(kind) {
  if (!(await commitPending())) return;
  await addRule({ kind, format: {}, applies: selectionText(), stop: false });
  focusGrid();
}

function gallery(anchor, title, sections, more) {
  popover(anchor, (pop) => {
    pop.classList.add("border-pop", "cf-menu", "cf-gallery");
    pop.append(el("div", { className: "pal-label", textContent: title }));
    for (const [label, choices] of sections) {
      if (label) pop.append(el("div", { className: "pal-label", textContent: label }));
      const grid = el("div", { className: "cf-gallery-grid" });
      for (const { kind, tip } of choices) {
        const b = el("button", { type: "button", className: "cf-gallery-item", title: tip }, visualSample(kind));
        b.addEventListener("click", () => {
          closePop();
          quickVisual(kind);
        });
        grid.append(b);
      }
      pop.append(grid);
    }
    const x = el("button", { className: "menu-item" }, el("span", { textContent: t("cf.gallery.more") }));
    x.addEventListener("click", () => {
      closePop();
      newRule(more);
    });
    pop.append(x);
  });
}

const barGallery = (anchor) =>
  gallery(anchor, t("cf.menu.bars"), [
    [t("cf.gallery.gradient"), BAR_COLORS.map((c) => ({ kind: defaultBar(c, true), tip: t("cf.gallery.bar", { c: `#${c}` }) }))],
    [t("cf.gallery.solid"), BAR_COLORS.map((c) => ({ kind: defaultBar(c, false), tip: t("cf.gallery.bar", { c: `#${c}` }) }))],
  ], defaultBar());

const scaleGallery = (anchor) =>
  gallery(anchor, t("cf.menu.scales"), [[null, Object.entries(SCALES).map(([id, colors]) => ({ kind: defaultScale(colors), tip: t(`cf.scale.${id}`) }))]], defaultScale(SCALES.gyr));

const iconGallery = (anchor) =>
  gallery(anchor, t("cf.menu.icons"), Object.entries(ICON_GROUPS).map(([g, sets]) => [t(`cf.icons.group.${g}`), sets.map((set) => ({ kind: defaultIcons(set), tip: t(`cf.set.${set}`) }))]), defaultIcons());

/* ---------- the ribbon ---------- */

function openMenu(anchor) {
  popover(anchor, (pop) => {
    pop.classList.add("border-pop", "cf-menu");
    const item = (label, fn) => {
      const x = el("button", { className: "menu-item" }, el("span", { textContent: label }));
      x.addEventListener("click", () => {
        closePop();
        fn();
      });
      pop.append(x);
    };
    const head = (label) => pop.append(el("div", { className: "pal-label", textContent: label }));
    head(t("cf.menu.highlight"));
    for (const q of ["greaterThan", "lessThan", "between", "equal", "textContains", "dateOccurring", "duplicates"]) item(t(`cf.quick.${q}`), () => quickRule(q));
    head(t("cf.menu.topbottom"));
    for (const q of ["top", "topPercent", "bottom", "bottomPercent", "above", "below"]) item(t(`cf.quick.${q}`), () => quickRule(q));
    // Data bars, color scales, icon sets: one row of three, each opening its gallery
    head(t("cf.menu.graphic"));
    const row = el("div", { className: "cf-menu-row" });
    for (const [label, open, sample] of [
      [t("cf.menu.bars"), barGallery, defaultBar()],
      [t("cf.menu.scales"), scaleGallery, defaultScale(SCALES.gyr)],
      [t("cf.menu.icons"), iconGallery, defaultIcons("3Arrows")],
    ]) {
      const b = el("button", { type: "button", className: "cf-menu-tile" }, visualSample(sample), el("span", { textContent: label }));
      b.addEventListener("click", () => open(anchor));
      row.append(b);
    }
    pop.append(row);
    head(t("cf.menu.more"));
    item(t("cf.menu.new"), () => newRule());
    item(t("cf.menu.clearsel"), () => clearRules(false));
    item(t("cf.menu.clearsheet"), () => clearRules(true));
    item(t("cf.menu.manage"), manager);
  });
}

/** Home › Styles. */
export function stylesGroup() {
  const g = el("div", { className: "group" });
  const cmds = el("div", { className: "cmds" });
  const b = el("button", { className: "cmd" });
  b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="4" width="18" height="16" rx="1.5"/><path d="M3 9h18M3 14h18M10 4v16"/><rect x="11" y="10" width="9" height="3" fill="currentColor" opacity=".35" stroke="none"/></svg><span>${t("cf.button")}</span>`;
  b.title = t("cf.button.tip");
  b.addEventListener("mousedown", (e) => e.preventDefault());
  b.addEventListener("click", () => openMenu(b));
  cmds.append(b, formatAsTableButton());
  g.append(cmds, el("span", { className: "label", textContent: t("group.styles") }));
  return g;
}

export function initCondFmt(statusFn) {
  setStatus = statusFn;
}
