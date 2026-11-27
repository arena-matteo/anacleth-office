// Anacleth Scribe: bulleted, numbered and multilevel lists (PAG-LST-001/003/006/008).
//
// A paragraph belongs to a list through its `num` attribute {id, lvl} (or through its style).
// doc.attrs.numbering holds the definitions as the core reads them from word/numbering.xml:
// `abs` (abstract definitions: up to nine levels with format, template text, start, indents)
// and `nums` (list instances: an abstract definition plus start overrides). Numbers are never
// stored: this module computes them in reading order and shows them as widgets.
import { Plugin, PluginKey } from "../../vendor/prosemirror-state/index.js";
import { Decoration, DecorationSet } from "../../vendor/prosemirror-view/index.js";
import { fontStack } from "../ui.js";
import { marksToProps, resolveParagraph } from "./styles.js";

const key = new PluginKey("lists");

/* ---------- formats ---------- */

function roman(n) {
  if (n <= 0 || n >= 4000) return String(n);
  const table = [[1000, "M"], [900, "CM"], [500, "D"], [400, "CD"], [100, "C"], [90, "XC"], [50, "L"], [40, "XL"], [10, "X"], [9, "IX"], [5, "V"], [4, "IV"], [1, "I"]];
  let out = "";
  for (const [v, s] of table) while (n >= v) (out += s), (n -= v);
  return out;
}
/** A, B, … Z, AA, BB, … (the letter repeated, as the reference does). */
function letters(n) {
  if (n <= 0) return String(n);
  const c = String.fromCharCode(65 + ((n - 1) % 26));
  return c.repeat(Math.floor((n - 1) / 26) + 1);
}
export function formatNumber(n, fmt) {
  switch (fmt) {
    case "decimalZero":
      return n < 10 && n >= 0 ? `0${n}` : String(n);
    case "upperRoman":
      return roman(n);
    case "lowerRoman":
      return roman(n).toLowerCase();
    case "upperLetter":
      return letters(n);
    case "lowerLetter":
      return letters(n).toLowerCase();
    case "ordinal":
      return `${n}°`;
    case "none":
    case "bullet":
      return "";
    default:
      return String(n);
  }
}

// Bullets of symbol fonts are stored as private-use characters: the glyph they show
const SYMBOL_GLYPHS = { 0xb7: "•", 0xa7: "▪", 0xd8: "➢", 0xfc: "✓", 0x76: "❖", 0x71: "❑", 0x6e: "■", 0x6c: "●", 0xa8: "◆", 0x9f: "•", 0x77: "◆", 0x2d: "–", 0xe0: "➔" };
export function bulletGlyph(text) {
  const c = String(text ?? "").codePointAt(0);
  if (c === undefined) return "";
  if (c >= 0xf000 && c <= 0xf0ff) return SYMBOL_GLYPHS[c - 0xf000] ?? "•";
  if (c === 0xb7) return "•";
  return String.fromCodePoint(c);
}

/* ---------- the library (PAG-LST-001/006) ---------- */

export const BULLETS = ["•", "○", "▪", "◆", "➢", "✓", "–"];
export const NUMBERS = [
  { fmt: "decimal", text: "%1." },
  { fmt: "decimal", text: "%1)" },
  { fmt: "upperRoman", text: "%1." },
  { fmt: "upperLetter", text: "%1." },
  { fmt: "lowerLetter", text: "%1)" },
  { fmt: "lowerLetter", text: "%1." },
  { fmt: "lowerRoman", text: "%1." },
];
const DEEPER = [{ fmt: "lowerLetter" }, { fmt: "lowerRoman" }, { fmt: "decimal" }];
const level = (i, x) => ({ start: 1, jc: "left", suff: "tab", indent: 720 * (i + 1), hanging: 360, r: [], ...x });

export function bulletLevels(glyph) {
  const cycle = [glyph, "○", "▪"];
  return Array.from({ length: 9 }, (_, i) => level(i, { fmt: "bullet", text: cycle[i % 3] }));
}
export function numberLevels(spec) {
  return Array.from({ length: 9 }, (_, i) => (i === 0 ? level(0, { fmt: spec.fmt, text: spec.text }) : level(i, { fmt: DEEPER[(i - 1) % 3].fmt, text: `%${i + 1}.` })));
}
export const MULTILEVEL = [
  {
    id: "outline",
    sample: ["1.", "1.1.", "1.1.1."],
    levels: () =>
      Array.from({ length: 9 }, (_, i) =>
        level(i, {
          fmt: "decimal",
          text: `${Array.from({ length: i + 1 }, (_, k) => `%${k + 1}`).join(".")}.`,
          indent: [360, 792, 1224, 1728, 2232, 2736, 3240, 3744, 4320][i],
          hanging: [360, 432, 504, 648, 792, 936, 1080, 1224, 1440][i],
        }),
      ),
  },
  {
    id: "paren",
    sample: ["1)", "a)", "i)"],
    levels: () => Array.from({ length: 9 }, (_, i) => level(i, { fmt: ["decimal", "lowerLetter", "lowerRoman"][i % 3], text: `%${i + 1})`, indent: 360 * (i + 1) })),
  },
  {
    id: "bullets",
    sample: ["•", "○", "▪"],
    levels: () => Array.from({ length: 9 }, (_, i) => level(i, { fmt: "bullet", text: ["•", "○", "▪"][i % 3], indent: 360 * (i + 1) })),
  },
];

/* ---------- reading the definitions ---------- */

const numbering = (doc) => doc.attrs.numbering ?? { abs: {}, nums: {} };

/** The list a paragraph belongs to: its own `num`, else its style's; null when none (id 0 cancels). */
export function numOf(doc, attrs) {
  const n = attrs.num ?? resolveParagraph(doc, attrs.style).p.num ?? null;
  return n && n.id ? { id: n.id, lvl: Math.max(0, Math.min(8, n.lvl ?? 0)) } : null;
}

/** The level definition of a list membership, or null. */
export function levelOf(doc, num) {
  if (!num) return null;
  const n = numbering(doc).nums?.[String(num.id)];
  const a = n && numbering(doc).abs?.[String(n.abs)];
  if (!a) return null;
  return a.levels?.[num.lvl] ?? level(num.lvl, { fmt: "decimal", text: `%${num.lvl + 1}.` });
}

/** "bullet" or "number": what kind of list a membership is. */
export function kindOf(doc, num) {
  const l = levelOf(doc, num);
  return l ? (l.fmt === "bullet" ? "bullet" : "number") : null;
}

/**
 * A paragraph's effective attributes: its style's, then its list level's indents, then its
 * own (direct) ones. Tab stops add up; "clear" stops remove a style's stop.
 */
export function effectiveParagraph(doc, attrs) {
  const base = { ...resolveParagraph(doc, attrs.style).p };
  const lvl = levelOf(doc, numOf(doc, attrs));
  if (lvl) {
    if (lvl.indent !== null && lvl.indent !== undefined) base.indent = lvl.indent;
    if (lvl.hanging !== null && lvl.hanging !== undefined) base.first = -lvl.hanging;
  }
  const out = { ...base };
  for (const [k, v] of Object.entries(attrs)) if (v !== null && v !== undefined && k !== "tabs") out[k] = v;
  if (attrs.tabs) {
    const own = attrs.tabs;
    const kept = (base.tabs ?? []).filter((b) => !own.some((o) => Math.abs(o.pos - b.pos) <= 5));
    out.tabs = [...kept, ...own.filter((o) => o.val !== "clear")].sort((a, b) => a.pos - b.pos);
  }
  return out;
}

/* ---------- numbering the document ---------- */

/** {pos → {text, lvl}} for every list paragraph, numbered in reading order. */
export function computeLabels(doc) {
  const out = new Map();
  const { abs = {}, nums = {} } = numbering(doc);
  const state = new Map(); // abstract id → {vals, seen, pending}
  // Every paragraph in reading order, those inside table cells too
  doc.descendants((node, pos) => {
    if (node.type.name !== "paragraph") return !node.isTextblock;
    const num = numOf(doc, node.attrs);
    if (!num) return false;
    const inst = nums[String(num.id)];
    const a = inst && abs[String(inst.abs)];
    if (!a) return false;
    const levels = a.levels ?? [];
    const def = levels[num.lvl] ?? level(num.lvl, { fmt: "decimal", text: `%${num.lvl + 1}.` });
    let st = state.get(String(inst.abs));
    if (!st) state.set(String(inst.abs), (st = { vals: Array(9).fill(null), seen: new Set(), pending: {} }));
    // The first paragraph of an instance applies its start overrides (restart, PAG-LST-003)
    if (!st.seen.has(String(num.id))) {
      st.seen.add(String(num.id));
      for (const [l, v] of Object.entries(inst.starts ?? {})) {
        st.vals[Number(l)] = null;
        st.pending[Number(l)] = v;
      }
    }
    const L = num.lvl;
    if (st.vals[L] === null) {
      st.vals[L] = st.pending[L] ?? def.start ?? 1;
      delete st.pending[L];
    } else st.vals[L] += 1;
    // Deeper levels start again after this one (unless their definition says otherwise)
    for (let k = L + 1; k < 9; k++) {
      const r = levels[k]?.restart;
      if (r === 0) continue;
      if (r === null || r === undefined || L <= r - 1) st.vals[k] = null;
    }
    let text;
    if (def.fmt === "bullet") text = bulletGlyph(def.text);
    else
      text = String(def.text ?? "").replace(/%([1-9])/g, (_, d) => {
        const i = Number(d) - 1;
        const v = st.vals[i] ?? levels[i]?.start ?? 1;
        return formatNumber(v, def.lgl && i < L ? "decimal" : levels[i]?.fmt ?? "decimal");
      });
    out.set(pos, { text, lvl: L, def });
    return false;
  });
  return out;
}

/* ---------- display ---------- */

function labelWidget(label) {
  const { def, text } = label;
  return () => {
    const s = document.createElement("span");
    s.className = "pm-num";
    s.contentEditable = "false";
    s.textContent = def.suff === "space" ? `${text} ` : text;
    const r = marksToProps(def.r ?? []);
    if (def.suff !== "space" && def.suff !== "nothing") s.style.minWidth = `${Math.max(0, def.hanging ?? 360) / 20}pt`;
    if (def.jc === "right" || def.jc === "end") s.style.textAlign = "right";
    else if (def.jc === "center") s.style.textAlign = "center";
    if (r.bold !== undefined) s.style.fontWeight = r.bold ? "700" : "400";
    if (r.italic !== undefined) s.style.fontStyle = r.italic ? "italic" : "normal";
    if (r.color) s.style.color = `#${r.color}`;
    if (r.size) s.style.fontSize = `${r.size}pt`;
    // Symbol fonts are shown with ordinary glyphs (bulletGlyph); other fonts are used
    if (r.font && !/^(symbol|wingdings.*|webdings)$/i.test(r.font)) s.style.fontFamily = fontStack(r.font);
    return s;
  };
}

function decorate(doc) {
  const decos = [];
  for (const [pos, label] of computeLabels(doc)) {
    const node = doc.nodeAt(pos);
    decos.push(Decoration.widget(pos + 1, labelWidget(label), { side: -1, key: `n:${label.text}:${label.def.hanging}:${label.def.suff}:${JSON.stringify(label.def.r ?? [])}`, ignoreSelection: true }));
    // The level's indents, unless the paragraph sets its own (PAG-LST-008)
    const style = [];
    if (node.attrs.indent === null && label.def.indent !== null && label.def.indent !== undefined) style.push(`margin-left:${label.def.indent / 20}pt`);
    if (node.attrs.first === null && label.def.hanging !== null && label.def.hanging !== undefined) style.push(`text-indent:${-label.def.hanging / 20}pt`);
    decos.push(Decoration.node(pos, pos + node.nodeSize, { class: "pm-list", ...(style.length ? { style: style.join(";") } : {}) }));
  }
  return DecorationSet.create(doc, decos);
}

export function listsPlugin() {
  return new Plugin({
    key,
    state: {
      init: (_c, state) => decorate(state.doc),
      apply: (tr, set, _old, state) => (tr.docChanged ? decorate(state.doc) : set),
    },
    props: { decorations: (state) => key.getState(state) },
  });
}

/* ---------- changing the definitions ---------- */

const nextId = (obj) => String(Math.max(0, ...Object.keys(obj ?? {}).map(Number).filter(Number.isFinite)) + 1);

/** A new list definition and instance: returns {numbering, id}. */
export function newList(doc, levels, starts = {}) {
  const n = numbering(doc);
  const abs = { ...(n.abs ?? {}) };
  const nums = { ...(n.nums ?? {}) };
  const a = nextId(abs);
  abs[a] = { levels, xml: null };
  const id = nextId(nums);
  nums[id] = { abs: a, starts, xml: null };
  return { numbering: { ...n, abs, nums }, id: Number(id) };
}

/** A new instance of an existing definition that starts again (Restart at 1, Set Numbering Value). */
export function restartList(doc, numId, lvl, value) {
  const n = numbering(doc);
  const inst = n.nums?.[String(numId)];
  if (!inst) return null;
  const nums = { ...(n.nums ?? {}) };
  const id = nextId(nums);
  nums[id] = { abs: inst.abs, starts: { [String(lvl)]: value }, xml: null };
  return { numbering: { ...n, nums }, id: Number(id) };
}

/** A copy of the definitions with one level of one list changed (Adjust List Indents). */
export function withLevel(doc, numId, lvl, patch) {
  const n = numbering(doc);
  const inst = n.nums?.[String(numId)];
  const a = inst && n.abs?.[String(inst.abs)];
  if (!a) return null;
  const levels = [...(a.levels ?? [])];
  while (levels.length < 9) levels.push(null);
  levels[lvl] = { ...(levels[lvl] ?? level(lvl, { fmt: "decimal", text: `%${lvl + 1}.` })), ...patch };
  for (let i = 0; i < 9; i++) levels[i] ??= level(i, { fmt: "decimal", text: `%${i + 1}.` });
  return { ...n, abs: { ...n.abs, [String(inst.abs)]: { ...a, levels, xml: null } } };
}
