// Anacleth Scribe: the Font dialog (PAG-TXT-014), the Paragraph dialog (PAG-PAR-009,
// PAG-UI-012) and the Tabs dialog (PAG-PAR-006). They show the selection's values (empty or
// indeterminate when it is mixed) and apply only what the user changed, as one undo step.
import { language, t } from "../i18n.js";
import { logger } from "../log.js";
import { el, sheetDialog } from "../sheetdlg.js";
import { FONT_NAMES, fontStack, palette, popover } from "../ui.js";
import { baseFormat, focus, formatAt, getState, getView, paragraphFormat, paragraphsOf, setMarks, setOpeners, setParagraphs, SIZES } from "./doc.js";
import { lineCss, UNDERLINES } from "./schema.js";
import { resolveParagraph } from "./styles.js";

const log = logger("scribe-dialogs");

/* ---------- units (PAG-PAR: indents in cm, spacing in pt) ---------- */

const dec = () => (language() === "it" ? "," : ".");
const num = (n, digits = 2) => {
  const s = Number(n.toFixed(digits)).toString();
  return s.replace(".", dec());
};
export const cm = (twips) => `${num(twips / 567)} cm`;
export const pt = (twips) => `${num(twips / 20, 1)} pt`;

/** Text such as "1,25 cm", "12pt", "0.5 in" → twips; `unit` when none is written. null if unreadable. */
export function parseLength(text, unit = "cm") {
  const m = String(text).trim().replace(",", ".").match(/^(-?\d*\.?\d+)\s*(cm|mm|pt|in|"|pi)?$/i);
  if (!m) return null;
  const n = Number(m[1]);
  const u = (m[2] || unit).toLowerCase();
  const tw = { cm: n * 567, mm: n * 56.7, pt: n * 20, in: n * 1440, '"': n * 1440, pi: n * 240 }[u];
  return Math.round(tw);
}

/* ---------- small building blocks ---------- */

const field = (label, control, cls = "fc-field") => el("label", { className: cls }, el("span", { textContent: label }), control);
const textBox = (value, cls = "") => el("input", { type: "text", value: value ?? "", className: cls });
function selectBox(options, value) {
  const s = el("select");
  for (const [v, label] of options) s.add(new Option(label, v));
  s.value = value ?? "";
  if (value === undefined) s.selectedIndex = -1; // mixed: nothing chosen
  return s;
}
/** A check box that can show "mixed" (undefined) and remembers whether the user touched it. */
function tristate(label, value) {
  const box = el("input", { type: "checkbox" });
  box.checked = value === true;
  box.indeterminate = value === undefined;
  box.dataset.touched = "";
  box.addEventListener("change", () => (box.dataset.touched = "1"));
  return { box, label: el("label", { className: "check" }, box, label) };
}
/** A list of choices next to a text box (font, style, size), like the reference's dialog. */
function pickList(values, box, onPick, look = () => ({})) {
  const list = el("div", { className: "fc-list sd-list" });
  const items = values.map(([v, label]) => {
    const b = el("button", { type: "button", className: "fc-item", textContent: label });
    Object.assign(b.style, look(v));
    b.addEventListener("click", () => {
      box.value = label;
      mark();
      onPick(v);
    });
    list.append(b);
    return [label, b];
  });
  const mark = () => {
    for (const [label, b] of items) b.setAttribute("aria-selected", String(label === box.value));
    list.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest" });
  };
  box.addEventListener("input", mark);
  setTimeout(mark);
  return list;
}
/** A colour button that opens the palette; `auto` is the "Automatic" label. */
function colorButton(value, auto, onPick) {
  const b = el("button", { type: "button", className: "sd-color" });
  const show = (hex) => {
    b.style.setProperty("--swatch", hex ? `#${hex}` : "transparent");
    b.textContent = hex ? `#${hex}` : hex === null ? auto : "—";
  };
  show(value);
  b.addEventListener("click", () =>
    popover(b, (pop) =>
      palette(pop, {
        autoLabel: auto,
        onPick: (hex) => {
          show(hex);
          onPick(hex);
        },
      }),
    ),
  );
  return b;
}
const tabsOf = (panes) => {
  const bar = el("div", { className: "fc-tabs", role: "tablist" });
  const body = el("div", { className: "fc-body sd-body" });
  const show = (name) => {
    body.replaceChildren(panes[name]);
    bar.querySelectorAll(".fc-tab").forEach((b) => b.setAttribute("aria-selected", String(b.dataset.tab === name)));
  };
  for (const [name, label] of Object.entries(panes._labels)) {
    const b = el("button", { type: "button", className: "fc-tab", textContent: label });
    b.dataset.tab = name;
    b.addEventListener("click", () => show(name));
    bar.append(b);
  }
  show(Object.keys(panes._labels)[0]);
  return el("div", {}, bar, body);
};
const busy = () => Boolean(document.querySelector(".overlay")) || !getState();

/* ---------- Font dialog (PAG-TXT-014) ---------- */

const STYLES = ["regular", "italic", "bold", "bolditalic"];

/**
 * The dialogs work on the selection, or on a `target` (a style being modified, PAG-STY-006):
 * {format(): values shown, base(): inherited run values, apply(changes), label}.
 */
export async function openFontDialog(target = null) {
  if (typeof target?.format !== "function") target = null; // called as an event handler
  if (!target && busy()) return;
  const f = target ? target.format() : formatAt();
  const def = target ? target.base() : baseFormat();
  const changed = {}; // what the user touched
  const st = f.bold === undefined || f.italic === undefined ? undefined : STYLES[(f.bold ? 2 : 0) + (f.italic ? 1 : 0)];

  const fontBox = textBox(f.font ?? "");
  const styleBox = textBox(st ? t(`scribe.fd.style.${st}`) : "");
  const sizeBox = textBox(f.size === undefined ? "" : num(f.size, 1));
  fontBox.addEventListener("input", () => (changed.font = true));
  sizeBox.addEventListener("input", () => (changed.size = true));
  let style = st;
  const fontList = pickList(FONT_NAMES.map((n) => [n, n]), fontBox, () => {
    changed.font = true;
    preview();
  }, (n) => ({ fontFamily: fontStack(n) }));
  const styleList = pickList(STYLES.map((s) => [s, t(`scribe.fd.style.${s}`)]), styleBox, (v) => {
    style = v;
    changed.style = true;
    preview();
  });
  styleBox.readOnly = true;
  const sizeList = pickList(SIZES.map((s) => [s, num(s, 1)]), sizeBox, () => {
    changed.size = true;
    preview();
  });
  let color = f.color;
  let uColor = f.underlineColor;
  const colorBtn = colorButton(f.color, t("fmt.color.auto"), (hex) => {
    color = hex;
    changed.color = true;
    preview();
  });
  const uSel = selectBox([["", t("scribe.fd.u.none")], ...UNDERLINES.map((u) => [u, t(`scribe.underline.${u}`)])], f.underline === undefined ? undefined : (f.underline ?? ""));
  uSel.addEventListener("change", () => {
    changed.underline = true;
    preview();
  });
  const uColorBtn = colorButton(f.underlineColor, t("fmt.color.auto"), (hex) => {
    uColor = hex;
    changed.underline = true;
    preview();
  });
  const fx = {
    strike: tristate(t("fmt.strike"), f.strike),
    dstrike: tristate(t("scribe.fd.dstrike"), f.dstrike),
    super: tristate(t("scribe.super"), f.script === undefined ? undefined : f.script === "super"),
    sub: tristate(t("scribe.sub"), f.script === undefined ? undefined : f.script === "sub"),
    smallcaps: tristate(t("scribe.fd.smallcaps"), f.smallcaps),
    caps: tristate(t("scribe.fd.caps"), f.caps),
    hidden: tristate(t("scribe.fd.hidden"), f.hidden),
  };
  // Pairs that exclude each other, as in the reference
  for (const [a, b] of [["strike", "dstrike"], ["super", "sub"], ["smallcaps", "caps"]]) {
    fx[a].box.addEventListener("change", () => {
      if (fx[a].box.checked) Object.assign(fx[b].box, { checked: false, indeterminate: false }), (fx[b].box.dataset.touched = "1");
    });
    fx[b].box.addEventListener("change", () => {
      if (fx[b].box.checked) Object.assign(fx[a].box, { checked: false, indeterminate: false }), (fx[a].box.dataset.touched = "1");
    });
  }
  for (const x of Object.values(fx)) x.box.addEventListener("change", () => preview());
  for (const b of [fontBox, sizeBox]) b.addEventListener("input", () => preview());

  const sample = el("span", { textContent: target?.label ?? sampleText() });
  const previewBox = el("div", { className: "fc-font-preview sd-preview" }, sample);
  function preview() {
    const s = sample.style;
    s.fontFamily = fontStack(fontBox.value.trim() || def.font);
    const size = Number(sizeBox.value.replace(",", "."));
    s.fontSize = `${Math.min(size > 0 ? size : def.size, 48)}pt`;
    s.fontWeight = style === "bold" || style === "bolditalic" ? "700" : "400";
    s.fontStyle = style === "italic" || style === "bolditalic" ? "italic" : "normal";
    s.color = color ? `#${color}` : "";
    const lines = [];
    if (uSel.value) lines.push("underline");
    if (fx.strike.box.checked || fx.dstrike.box.checked) lines.push("line-through");
    s.textDecorationLine = lines.join(" ") || "none";
    s.textDecorationStyle = fx.dstrike.box.checked || uSel.value === "double" ? "double" : uSel.value === "wave" ? "wavy" : uSel.value === "dotted" ? "dotted" : uSel.value === "dash" ? "dashed" : "solid";
    s.textDecorationColor = uColor ? `#${uColor}` : "";
    s.textTransform = fx.caps.box.checked ? "uppercase" : "none";
    s.fontVariant = fx.smallcaps.box.checked ? "small-caps" : "normal";
    s.verticalAlign = fx.super.box.checked ? "super" : fx.sub.box.checked ? "sub" : "baseline";
    s.opacity = fx.hidden.box.checked ? "0.45" : "1";
  }
  preview();

  const col = (label, box, list) => el("div", { className: "sd-col" }, el("span", { className: "sd-label", textContent: label }), box, list);
  const body = el(
    "div",
    { className: "sd-font" },
    el("div", { className: "sd-row3" }, col(t("scribe.fd.font"), fontBox, fontList), col(t("scribe.fd.style"), styleBox, styleList), col(t("scribe.fd.size"), sizeBox, sizeList)),
    el("div", { className: "sd-row3 sd-row-tight" }, field(t("fmt.color.tip"), colorBtn, "sd-stack"), field(t("scribe.fd.u.style"), uSel, "sd-stack"), field(t("scribe.fd.u.color"), uColorBtn, "sd-stack")),
    el("h3", { textContent: t("scribe.fd.effects") }),
    el("div", { className: "sd-effects" }, el("div", {}, fx.strike.label, fx.dstrike.label, fx.super.label, fx.sub.label), el("div", {}, fx.smallcaps.label, fx.caps.label, fx.hidden.label)),
    el("h3", { textContent: t("scribe.preview") }),
    previewBox,
  );
  const button = await sheetDialog({
    title: t("scribe.fd.title"),
    body,
    cls: "fc-dialog sd-dialog",
    buttons: [
      { id: "cancel", label: t("btn.cancel") },
      {
        id: "ok",
        label: t("btn.ok"),
        primary: true,
        onClick: () => {
          if (changed.size) {
            const v = Number(sizeBox.value.replace(",", "."));
            if (!(v >= 1 && v <= 1638)) {
              sizeBox.focus();
              sizeBox.select();
              return false;
            }
          }
          return true;
        },
      },
    ],
  });
  if (button !== "ok") {
    if (!target) focus();
    return;
  }
  const pairs = [];
  const fam = fontBox.value.trim();
  if (changed.font && fam) pairs.push(["font", fam === def.font ? null : { family: fam }]);
  if (changed.size) {
    const v = Math.round(Number(sizeBox.value.replace(",", ".")) * 2) / 2;
    pairs.push(["size", v === def.size ? null : { pt: v }]);
  }
  if (changed.style && style) {
    pairs.push(["bold", style === "bold" || style === "bolditalic" ? {} : null]);
    pairs.push(["italic", style === "italic" || style === "bolditalic" ? {} : null]);
  }
  if (changed.color) pairs.push(["color", color ? { hex: color } : null]);
  if (changed.underline) pairs.push(["underline", uSel.value ? { style: uSel.value, color: uColor ?? null } : null]);
  const touched = (k) => fx[k].box.dataset.touched === "1";
  for (const k of ["strike", "dstrike", "smallcaps", "caps", "hidden"]) if (touched(k)) pairs.push([k, fx[k].box.checked ? {} : null]);
  if (touched("super") || touched("sub")) pairs.push(["script", fx.super.box.checked ? { v: "super" } : fx.sub.box.checked ? { v: "sub" } : null]);
  log.info(`font dialog${target ? " (style)" : ""}: ${pairs.length ? pairs.map(([n]) => n).join(", ") : "nothing changed"}`);
  if (target) {
    if (pairs.length) target.apply(pairs);
  } else if (pairs.length) setMarks(pairs);
  else focus();
}

function sampleText() {
  const s = getState();
  const text = s.selection.empty ? "" : s.doc.textBetween(s.selection.from, s.selection.to, " ").trim();
  return text ? text.slice(0, 40) : "Anacleth Scribe";
}

/* ---------- Paragraph dialog (PAG-PAR-009) ---------- */

const ALIGN = ["left", "center", "right", "justify"];
const LINE_KINDS = ["single", "onehalf", "double", "atLeast", "exact", "multiple"];

function lineKind(line, rule) {
  if (line === undefined || rule === undefined) return undefined;
  if (rule === "exact") return "exact";
  if (rule === "atLeast") return "atLeast";
  return line === 240 ? "single" : line === 360 ? "onehalf" : line === 480 ? "double" : "multiple";
}

export async function openParagraphDialog(target = null) {
  if (typeof target?.format !== "function") target = null; // called as an event handler
  if (!target && busy()) return;
  const f = target ? target.format() : paragraphFormat();
  const changed = new Set();
  const touch = (k) => () => {
    changed.add(k);
    draw();
  };

  const alignSel = selectBox(ALIGN.map((a) => [a, t(`scribe.pd.align.${a}`)]), f.align);
  const outlineSel = selectBox([["", t("scribe.pd.outline.body")], ...[0, 1, 2, 3, 4, 5, 6, 7, 8].map((n) => [String(n), t("scribe.pd.outline.level", { n: n + 1 })])], f.outline === undefined ? undefined : f.outline === null ? "" : String(f.outline));
  const left = textBox(f.indent === undefined ? "" : cm(f.indent));
  const right = textBox(f.right === undefined ? "" : cm(f.right));
  const special = f.first === undefined ? undefined : f.first > 0 ? "first" : f.first < 0 ? "hanging" : "";
  const specialSel = selectBox([["", t("scribe.pd.special.none")], ["first", t("scribe.pd.special.first")], ["hanging", t("scribe.pd.special.hanging")]], special);
  const by = textBox(f.first === undefined || f.first === 0 ? "" : cm(Math.abs(f.first)));
  const spaceText = (v) => (v === undefined ? "" : v === "auto" ? t("scribe.pd.auto") : pt(v));
  const before = textBox(spaceText(f.before));
  const after = textBox(spaceText(f.after));
  const contextual = tristate(t("scribe.pd.contextual"), f.contextual);
  const kind = lineKind(f.line, f.lineRule);
  const lineSel = selectBox(LINE_KINDS.map((k) => [k, t(`scribe.pd.line.${k}`)]), kind);
  const at = textBox(kind === "atLeast" || kind === "exact" ? pt(f.line) : kind === "multiple" ? num(f.line / 240) : "");
  const syncAt = () => {
    const k = lineSel.value;
    at.disabled = ["single", "onehalf", "double"].includes(k);
    if (at.disabled) at.value = "";
    else if (!at.value) at.value = k === "multiple" ? num(3) : pt(240);
  };
  syncAt();
  lineSel.addEventListener("change", () => {
    at.value = "";
    syncAt();
    touch("line")();
  });
  specialSel.addEventListener("change", () => {
    if (!specialSel.value) by.value = "";
    else if (!by.value) by.value = cm(567 * 1.25);
    touch("first")();
  });
  alignSel.addEventListener("change", touch("align"));
  outlineSel.addEventListener("change", touch("outline"));
  for (const [box, k] of [[left, "indent"], [right, "right"], [by, "first"], [before, "before"], [after, "after"], [at, "line"]]) box.addEventListener("input", touch(k));
  contextual.box.addEventListener("change", touch("contextual"));

  const flow = {
    widowControl: tristate(t("scribe.pd.widow"), f.widowControl),
    keepNext: tristate(t("scribe.pd.keepNext"), f.keepNext),
    keepLines: tristate(t("scribe.pd.keepLines"), f.keepLines),
    pageBreakBefore: tristate(t("scribe.pd.pbb"), f.pageBreakBefore),
    noLineNumbers: tristate(t("scribe.pd.noLineNumbers"), f.noLineNumbers),
    noHyphen: tristate(t("scribe.pd.noHyphen"), f.noHyphen),
  };

  // Preview: grey paragraphs around a sample shaped by the current values (scaled down)
  const sampleP = el("div", { className: "pd-sample", textContent: t("scribe.pd.sample") });
  const grey = (n) => el("div", { className: "pd-grey" }, ...Array.from({ length: n }, () => el("i")));
  const previewBox = el("div", { className: "pd-preview" }, grey(2), sampleP, grey(3));
  function read(box, unit) {
    const v = box.value.trim();
    if (!v) return undefined;
    if (unit === "pt" && v.toLowerCase() === t("scribe.pd.auto").toLowerCase()) return "auto";
    return parseLength(v, unit);
  }
  function lineValue() {
    const k = lineSel.value;
    if (k === "single") return { line: 240, lineRule: "auto" };
    if (k === "onehalf") return { line: 360, lineRule: "auto" };
    if (k === "double") return { line: 480, lineRule: "auto" };
    if (k === "multiple") {
      const m = Number(at.value.replace(",", "."));
      return m > 0 && m <= 132 ? { line: Math.round(m * 240), lineRule: "auto" } : null;
    }
    if (k === "atLeast" || k === "exact") {
      const v = parseLength(at.value, "pt");
      return v !== null && v > 0 ? { line: v, lineRule: k } : null;
    }
    return undefined;
  }
  function draw() {
    const s = sampleP.style;
    const scale = 0.45; // twips → preview px
    const px = (tw) => `${((tw ?? 0) / 15) * scale}px`;
    s.marginLeft = px(read(left, "cm") ?? 0);
    s.marginRight = px(read(right, "cm") ?? 0);
    const b = read(by, "cm") ?? 0;
    s.textIndent = specialSel.value === "first" ? px(b) : specialSel.value === "hanging" ? `-${px(b)}` : "0";
    const bv = read(before, "pt");
    const av = read(after, "pt");
    s.marginTop = bv === "auto" ? px(280) : px(bv ?? 0);
    s.marginBottom = av === "auto" ? px(280) : px(av ?? 0);
    s.textAlign = alignSel.value || "left";
    const lv = lineValue();
    s.lineHeight = lv ? (lv.lineRule === "auto" ? lineCss(lv.line, "auto") : `${(lv.line / 20) * scale * 1.33}px`) : "";
  }
  draw();

  const grid = (...rows) => el("div", { className: "pd-grid" }, ...rows.flat());
  const indents = el(
    "div",
    {},
    el("h3", { textContent: t("scribe.pd.general") }),
    grid(field(t("scribe.pd.align"), alignSel), field(t("scribe.pd.outline"), outlineSel)),
    el("h3", { textContent: t("scribe.pd.indents") }),
    grid(field(t("scribe.pd.left"), left), field(t("scribe.pd.special"), specialSel), field(t("scribe.pd.right"), right), field(t("scribe.pd.by"), by)),
    el("h3", { textContent: t("scribe.pd.spacing") }),
    grid(field(t("scribe.pd.before"), before), field(t("scribe.pd.line"), lineSel), field(t("scribe.pd.after"), after), field(t("scribe.pd.at"), at)),
    contextual.label,
    el("h3", { textContent: t("scribe.preview") }),
    previewBox,
  );
  const breaks = el(
    "div",
    {},
    el("h3", { textContent: t("scribe.pd.pagination") }),
    flow.widowControl.label,
    flow.keepNext.label,
    flow.keepLines.label,
    flow.pageBreakBefore.label,
    el("h3", { textContent: t("scribe.pd.exceptions") }),
    flow.noLineNumbers.label,
    flow.noHyphen.label,
  );
  const body = tabsOf({ _labels: { indents: t("scribe.pd.tab.indents"), breaks: t("scribe.pd.tab.breaks") }, indents, breaks });
  const button = await sheetDialog({
    title: t("scribe.pd.title"),
    body,
    cls: "fc-dialog sd-dialog",
    buttons: [
      { id: "tabs", label: t("scribe.pd.tabs"), left: true },
      { id: "cancel", label: t("btn.cancel") },
      {
        id: "ok",
        label: t("btn.ok"),
        primary: true,
        onClick: () => {
          // Values that cannot be read keep the dialog open on the field
          for (const [box, k, unit] of [[left, "indent", "cm"], [right, "right", "cm"], [by, "first", "cm"], [before, "before", "pt"], [after, "after", "pt"]]) {
            if (changed.has(k) && box.value.trim() && read(box, unit) === null) {
              box.focus();
              box.select();
              return false;
            }
          }
          if (changed.has("line") && lineValue() === null) {
            at.focus();
            at.select();
            return false;
          }
          return true;
        },
      },
    ],
  });
  if (button === "tabs") {
    applyParagraph();
    return openTabsDialog(target);
  }
  if (button !== "ok") {
    if (!target) focus();
    return;
  }
  applyParagraph();

  function applyParagraph() {
    const patch = {};
    if (changed.has("align") && alignSel.value) patch.align = alignSel.value === "left" ? null : alignSel.value;
    if (changed.has("outline") && outlineSel.selectedIndex >= 0) patch.outline = outlineSel.value === "" ? null : Number(outlineSel.value);
    for (const [box, k] of [[left, "indent"], [right, "right"]]) if (changed.has(k)) patch[k] = read(box, "cm") ?? 0;
    if (changed.has("first")) {
      const b = Math.abs(read(by, "cm") ?? 0);
      patch.first = specialSel.value === "first" ? b : specialSel.value === "hanging" ? -b : 0;
    }
    for (const [box, k] of [[before, "before"], [after, "after"]]) {
      if (!changed.has(k)) continue;
      const v = read(box, "pt");
      if (v === "auto") Object.assign(patch, { [`${k}Auto`]: true, [k]: null });
      else if (v !== undefined && v !== null) Object.assign(patch, { [`${k}Auto`]: null, [k]: Math.max(0, v) });
    }
    if (changed.has("line")) {
      const lv = lineValue();
      if (lv) Object.assign(patch, lv);
    }
    if (contextual.box.dataset.touched) patch.contextual = contextual.box.checked;
    for (const [k, x] of Object.entries(flow)) if (x.box.dataset.touched) patch[k] = x.box.checked;
    log.info(`paragraph dialog${target ? " (style)" : ""}: ${Object.keys(patch).join(", ") || "nothing changed"}`);
    if (target) {
      if (Object.keys(patch).length) target.apply(patch);
    } else if (Object.keys(patch).length) setParagraphs(() => patch, "dialog");
    else focus();
  }
}

/* ---------- Tabs dialog (PAG-PAR-006) ---------- */

const TAB_ALIGN = ["left", "center", "right", "decimal", "bar"];
const LEADERS = ["none", "dot", "hyphen", "underscore"];

export async function openTabsDialog(target = null) {
  if (typeof target?.format !== "function") target = null; // called as an event handler
  if (!target && busy()) return;
  const f = target ? target.format() : paragraphFormat();
  const view = getView();
  const all = f.tabs ?? (getState().selection.$from.parent.attrs.tabs || []);
  // "Clear" entries remove a stop inherited from the style: kept as they are, not listed
  const clears = all.filter((s) => s.val === "clear");
  let stops = all.filter((s) => s.val !== "clear").map((s) => ({ ...s }));
  let interval = getState().doc.attrs.tab || 709;
  let changed = false;

  const posBox = textBox("");
  const list = el("div", { className: "fc-list sd-list tabs-list" });
  const defBox = textBox(cm(interval));
  const alignRadios = el("div", { className: "sd-radios" });
  const leaderRadios = el("div", { className: "sd-radios" });
  const radio = (group, value, label, checked) => {
    const r = el("input", { type: "radio", name: group, value, checked });
    return el("label", { className: "check" }, r, label);
  };
  TAB_ALIGN.forEach((a, i) => alignRadios.append(radio("tab-align", a, t(`scribe.td.align.${a}`), i === 0)));
  LEADERS.forEach((l, i) => leaderRadios.append(radio("tab-leader", l, t(`scribe.td.leader.${l}`), i === 0)));
  const chosen = (group) => document.querySelector(`input[name="${group}"]:checked`)?.value;
  const select = (s) => {
    posBox.value = cm(s.pos);
    for (const r of alignRadios.querySelectorAll("input")) r.checked = r.value === (s.val === "end" ? "right" : s.val === "start" ? "left" : s.val);
    for (const r of leaderRadios.querySelectorAll("input")) r.checked = r.value === (LEADERS.includes(s.leader) ? s.leader : "none");
    render();
  };
  function render() {
    stops.sort((a, b) => a.pos - b.pos);
    list.replaceChildren(
      ...stops.map((s) => {
        const b = el("button", { type: "button", className: "fc-item", textContent: `${cm(s.pos)} · ${t(`scribe.td.align.${TAB_ALIGN.includes(s.val) ? s.val : "left"}`)}` });
        b.setAttribute("aria-selected", String(cm(s.pos) === posBox.value));
        b.addEventListener("click", () => select(s));
        return b;
      }),
    );
    if (!stops.length) list.append(el("span", { className: "fc-hint", textContent: t("scribe.td.none") }));
  }
  render();
  const set = () => {
    const pos = parseLength(posBox.value, "cm");
    if (pos === null || pos < 0 || pos > 31680) {
      posBox.focus();
      posBox.select();
      return false;
    }
    stops = stops.filter((s) => Math.abs(s.pos - pos) > 5);
    stops.push({ pos, val: chosen("tab-align") ?? "left", leader: chosen("tab-leader") ?? "none" });
    changed = true;
    posBox.value = cm(pos);
    render();
    return false;
  };
  const clear = () => {
    const pos = parseLength(posBox.value, "cm");
    if (pos !== null) {
      stops = stops.filter((s) => Math.abs(s.pos - pos) > 5);
      changed = true;
      posBox.value = "";
      render();
    }
    return false;
  };
  const clearAll = () => {
    stops = [];
    changed = true;
    posBox.value = "";
    render();
    return false;
  };
  posBox.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      e.stopPropagation();
      set();
    }
  });
  const body = el(
    "div",
    { className: "td-body" },
    el("div", { className: "sd-col" }, el("span", { className: "sd-label", textContent: t("scribe.td.position") }), posBox, list),
    el(
      "div",
      { className: "sd-col" },
      field(t("scribe.td.default"), defBox, "sd-stack"),
      el("h3", { textContent: t("scribe.td.align") }),
      alignRadios,
      el("h3", { textContent: t("scribe.td.leader") }),
      leaderRadios,
    ),
  );
  const button = await sheetDialog({
    title: t("scribe.td.title"),
    body,
    cls: "fc-dialog sd-dialog td-dialog",
    buttons: [
      { id: "set", label: t("scribe.td.set"), left: true, keep: true, onClick: set },
      { id: "clear", label: t("scribe.td.clear"), left: true, keep: true, onClick: clear },
      { id: "clearAll", label: t("scribe.td.clearAll"), left: true, keep: true, onClick: clearAll },
      { id: "cancel", label: t("btn.cancel") },
      {
        id: "ok",
        label: t("btn.ok"),
        primary: true,
        onClick: () => {
          // A position typed but not set yet is set by OK, as in the reference
          if (posBox.value.trim() && !stops.some((s) => cm(s.pos) === posBox.value.trim())) set();
          const d = parseLength(defBox.value, "cm");
          if (d === null || d <= 0) {
            defBox.focus();
            defBox.select();
            return false;
          }
          if (d !== interval) {
            interval = d;
            changed = true;
          }
          return true;
        },
      },
    ],
  });
  if (button !== "ok" || !changed) {
    if (!target) focus();
    return;
  }
  log.info(`tabs dialog${target ? " (style)" : ""}: ${stops.length} stop(s), default ${interval} twips`);
  const kept = clears.filter((c) => !stops.some((s) => Math.abs(s.pos - c.pos) <= 5));
  const result = [...stops.map((s) => ({ pos: s.pos, val: s.val, leader: s.leader })), ...kept];
  const docAttrs = interval !== (view.state.doc.attrs.tab || 709) ? { tab: interval } : null;
  if (target) {
    target.apply({ tabs: result.length ? result : null }, docAttrs);
    return;
  }
  // Stops of the paragraph style: kept by the style, removed with a "clear" stop (PAG-PAR-006)
  const state = getState();
  const first = paragraphsOf(state)[0]?.node;
  const styleTabs = first ? (resolveParagraph(state.doc, first.attrs.style).p.tabs ?? []) : [];
  const same = (a, b) => Math.abs(a.pos - b.pos) <= 5 && a.val === b.val && (a.leader ?? "none") === (b.leader ?? "none");
  const own = result.filter((r) => r.val === "clear" || !styleTabs.some((st) => same(st, r)));
  for (const st of styleTabs) if (!result.some((r) => Math.abs(r.pos - st.pos) <= 5)) own.push({ pos: st.pos, val: "clear", leader: "none" });
  setParagraphs(() => ({ tabs: own.length ? own : null }), "tabs", docAttrs);
}

export function initDialogs() {
  setOpeners({ font: openFontDialog, paragraph: openParagraphDialog, tabs: openTabsDialog });
}
