// Anacleth Scribe: paragraph and character styles (PAG-STY-001..009).
//
// The document's styles live in doc.attrs.styles, in the form the core reads them from
// word/styles.xml (src-tauri/src/files/docx_styles.rs): {id, type, name, basedOn, next, link,
// default, primary, priority, p: paragraph attributes, r: marks, xml}. Changing a style replaces
// the list (one undo step) and drops its `xml`, so the core writes it anew. Built-in styles not
// yet in the document are "latent": they come from BUILTIN and are added when first used.
//
// The look of styles is a style sheet generated from the definitions (each style resolved
// through its "based on" chain); direct formatting stays inline and wins over it.
import { Plugin, PluginKey } from "../../vendor/prosemirror-state/index.js";
import { t } from "../i18n.js";
import { fontStack } from "../ui.js";
import { HIGHLIGHTS, lineCss, TOGGLES } from "./schema.js";

const key = new PluginKey("styles");

/* ---------- built-in styles (the product's own formatting) ---------- */

const HEAD = "1F4E79";
const HEAD2 = "2E74B5";
const major = { type: "font", attrs: { family: "@major" } }; // the theme's heading font
const size = (pt) => ({ type: "size", attrs: { pt } });
const color = (hex) => ({ type: "color", attrs: { hex } });
const B = { type: "bold" };
const I = { type: "italic" };

function heading(n) {
  const look = [
    [[major, size(16), color(HEAD)], { before: 360, after: 120 }],
    [[major, size(13), color(HEAD2)], { before: 200, after: 80 }],
    [[major, size(12), color(HEAD)], { before: 160, after: 40 }],
    [[major, I, color(HEAD2)], { before: 120, after: 0 }],
    [[major, color(HEAD2)], { before: 120, after: 0 }],
    [[major, color(HEAD)], { before: 40, after: 0 }],
    [[major, I, color(HEAD)], { before: 40, after: 0 }],
    [[major, size(10.5), color("404040")], { before: 40, after: 0 }],
    [[major, I, size(10.5), color("404040")], { before: 40, after: 0 }],
  ][n - 1];
  return {
    id: `Heading${n}`, type: "paragraph", name: `heading ${n}`, basedOn: "Normal", next: "Normal",
    primary: n <= 3, priority: 9, unhide: n > 1, p: { keepNext: true, keepLines: true, outline: n - 1, ...look[1] }, r: look[0],
  };
}

export const BUILTIN = [
  { id: "Normal", type: "paragraph", name: "Normal", default: true, primary: true, priority: 0, p: {}, r: [] },
  { id: "NoSpacing", type: "paragraph", name: "No Spacing", primary: true, priority: 1, p: { after: 0, line: 240, lineRule: "auto" }, r: [] },
  ...[1, 2, 3, 4, 5, 6, 7, 8, 9].map(heading),
  { id: "Title", type: "paragraph", name: "Title", basedOn: "Normal", next: "Normal", primary: true, priority: 10, p: { after: 80, contextual: true, line: 240, lineRule: "auto" }, r: [major, size(28)] },
  { id: "Subtitle", type: "paragraph", name: "Subtitle", basedOn: "Normal", next: "Normal", primary: true, priority: 11, p: { after: 160 }, r: [size(14), color("595959")] },
  { id: "Quote", type: "paragraph", name: "Quote", basedOn: "Normal", next: "Normal", primary: true, priority: 29, p: { before: 200, after: 160, indent: 864, right: 864, align: "center" }, r: [I, color("404040")] },
  { id: "IntenseQuote", type: "paragraph", name: "Intense Quote", basedOn: "Normal", next: "Normal", primary: true, priority: 30, p: { before: 360, after: 360, indent: 864, right: 864, align: "center" }, r: [I, color(HEAD)] },
  { id: "ListParagraph", type: "paragraph", name: "List Paragraph", basedOn: "Normal", primary: true, priority: 34, p: { indent: 720, contextual: true }, r: [] },
  { id: "Caption", type: "paragraph", name: "caption", basedOn: "Normal", next: "Normal", primary: false, priority: 35, unhide: true, p: { after: 200, line: 240, lineRule: "auto" }, r: [I, size(9), color("44546A")] },
  // Table of contents (PAG-REF-002): its title (not itself in the table) and the levels
  { id: "TOCHeading", type: "paragraph", name: "TOC Heading", basedOn: "Heading1", next: "Normal", primary: false, priority: 39, unhide: true, p: { outline: 9 }, r: [] },
  ...[1, 2, 3, 4, 5, 6, 7, 8, 9].map((n) => ({ id: `TOC${n}`, type: "paragraph", name: `toc ${n}`, basedOn: "Normal", next: "Normal", primary: false, priority: 39, unhide: true, p: { after: 100, indent: (n - 1) * 220 }, r: [] })),
  // Footnotes and endnotes (PAG-REF-004)
  { id: "FootnoteText", type: "paragraph", name: "footnote text", basedOn: "Normal", primary: false, priority: 99, unhide: true, p: { after: 0, line: 240, lineRule: "auto" }, r: [size(10)] },
  { id: "FootnoteReference", type: "character", name: "footnote reference", primary: false, priority: 99, unhide: true, r: [{ type: "script", attrs: { v: "super" } }] },
  { id: "EndnoteText", type: "paragraph", name: "endnote text", basedOn: "Normal", primary: false, priority: 99, unhide: true, p: { after: 0, line: 240, lineRule: "auto" }, r: [size(10)] },
  { id: "EndnoteReference", type: "character", name: "endnote reference", primary: false, priority: 99, unhide: true, r: [{ type: "script", attrs: { v: "super" } }] },
  { id: "Hyperlink", type: "character", name: "Hyperlink", primary: false, priority: 99, unhide: true, r: [color("0563C1"), { type: "underline", attrs: { style: "single", color: null } }] },
  { id: "SubtleEmphasis", type: "character", name: "Subtle Emphasis", primary: true, priority: 19, r: [I, color("404040")] },
  { id: "Emphasis", type: "character", name: "Emphasis", primary: true, priority: 20, r: [I] },
  { id: "IntenseEmphasis", type: "character", name: "Intense Emphasis", primary: true, priority: 21, r: [I, color(HEAD)] },
  { id: "Strong", type: "character", name: "Strong", primary: true, priority: 22, r: [B] },
];

const norm = (name) => String(name ?? "").toLowerCase().replace(/\s+/g, "");
const builtinNamed = (name) => BUILTIN.find((b) => norm(b.name) === norm(name));
const isBuiltin = (st) => Boolean(builtinNamed(st.name));
export { isBuiltin };

/* ---------- looking styles up ---------- */

export const stylesOf = (doc) => (doc.attrs.styles ?? []).filter((s) => !s.deleted);

/** The default paragraph style's id ("Normal" in most files). */
export function defaultId(doc) {
  return stylesOf(doc).find((s) => s.type === "paragraph" && s.default)?.id ?? "Normal";
}

/** A style by id: the document's, else a built-in with that id (latent). */
export function styleById(doc, id) {
  if (!id) return null;
  const list = stylesOf(doc);
  const own = list.find((s) => s.id === id);
  if (own) return own;
  const b = BUILTIN.find((x) => x.id === id);
  // A built-in the document already has under another id is that one
  return b && !list.some((s) => norm(s.name) === norm(b.name)) ? b : null;
}

/** The name shown to the user: built-in styles in the interface language (PAG-STY-003). */
export function styleLabel(st) {
  if (!st) return "";
  const k = `scribe.sty.${norm(st.name)}`;
  const s = t(k);
  return s === k ? st.name || st.id : s;
}

/** Every style the user can pick: the document's (paragraph and character) and the latent built-ins. */
export function allStyles(doc) {
  const list = stylesOf(doc).filter((s) => s.type === "paragraph" || s.type === "character");
  const latent = BUILTIN.filter((b) => !list.some((s) => norm(s.name) === norm(b.name) || s.id === b.id)).map((b) => ({ ...b, latent: true }));
  return [...list, ...latent];
}

/** Styles of the gallery (PAG-STY-005): primary ones by priority, Normal first. */
export function galleryStyles(doc) {
  // Files from other programs may not flag built-in styles for the gallery: they take the
  // flag and the order of Scribe's built-ins. The default style always comes first.
  const def = defaultId(doc);
  const prio = (s) => (s.id === def ? -1 : (s.priority ?? builtinNamed(s.name)?.priority ?? 99));
  return allStyles(doc)
    .filter((s) => s.id === def || ((s.primary || builtinNamed(s.name)?.primary) && !s.semiHidden))
    .sort((a, b) => prio(a) - prio(b) || styleLabel(a).localeCompare(styleLabel(b)));
}

/* ---------- resolving a style into properties ---------- */

/** Run properties of a list of marks, as plain values. */
export function marksToProps(marks, into = {}, doc = null) {
  for (const m of marks ?? []) {
    const a = m.attrs ?? {};
    const name = m.type?.name ?? m.type;
    if (TOGGLES.includes(name)) into[name] = !a.off;
    else if (name === "underline") into.underline = a.style === "none" ? null : { style: a.style ?? "single", color: a.color ?? null };
    else if (name === "font") into.font = a.family === "@major" ? (doc?.attrs.major ?? "Calibri Light") : a.family;
    else if (name === "size") into.size = a.pt;
    else if (name === "color") into.color = a.hex;
    else if (name === "highlight") into.highlight = a.color;
    else if (name === "shading") into.shading = a.fill;
    else if (name === "script") into.script = a.v;
  }
  return into;
}

/** Tab stops of a style chain: later lists add stops; "clear" removes one. */
function mergeTabs(base, own) {
  if (!own) return base;
  const out = (base ?? []).filter((b) => !own.some((o) => Math.abs(o.pos - b.pos) <= 5));
  for (const o of own) if (o.val !== "clear") out.push(o);
  return out.sort((a, b) => a.pos - b.pos);
}

/** The chain of a style from the root ancestor to itself (cycles broken; PAG-STY-001). */
function chain(doc, id, type) {
  const out = [];
  const seen = new Set();
  for (let st = styleById(doc, id); st && !seen.has(st.id) && out.length < 20; st = styleById(doc, st.basedOn)) {
    if (type && st.type !== type) break;
    seen.add(st.id);
    out.unshift(st);
  }
  return out;
}

const cache = new WeakMap(); // doc.attrs.styles → Map(id → resolved)
/** A paragraph style resolved through its chain: {p, r} (r as plain properties). */
export function resolveParagraph(doc, id) {
  const sid = id ?? defaultId(doc);
  const holder = doc.attrs.styles ?? BUILTIN;
  let m = cache.get(holder);
  if (!m) cache.set(holder, (m = new Map()));
  const k = `p:${sid}:${doc.attrs.major}`;
  if (m.has(k)) return m.get(k);
  let list = chain(doc, sid, "paragraph");
  // A paragraph whose style is missing looks like the default style
  if (!list.length && sid !== defaultId(doc)) list = chain(doc, defaultId(doc), "paragraph");
  const p = {};
  const r = {};
  for (const st of list) {
    for (const [k2, v] of Object.entries(st.p ?? {})) {
      if (v === null || v === undefined) continue;
      p[k2] = k2 === "tabs" ? mergeTabs(p.tabs, v) : v;
    }
    marksToProps(st.r, r, doc);
  }
  const out = { p, r, ids: list.map((s) => s.id) };
  m.set(k, out);
  return out;
}

/** A character style resolved through its chain (plain run properties). */
export function resolveCharacter(doc, id) {
  const r = {};
  for (const st of chain(doc, id, "character")) marksToProps(st.r, r, doc);
  return r;
}

/** The style a paragraph shows (its own or the default). */
export const paragraphStyleId = (doc, attrs) => attrs.style ?? defaultId(doc);

/* ---------- the style sheet ---------- */

const esc = (s) => String(s).replace(/["\\]/g, "\\$&");

/** CSS for run properties; `full` resets what is not set (paragraph styles). */
function runCss(r, doc, full) {
  const out = [];
  const d = doc.attrs;
  // Unset values fall back on what a table style gives the cell (tables.js), then the defaults
  if (r.font) out.push(`font-family:${fontStack(r.font)}`);
  else if (full) out.push(`font-family:var(--tbl-font, ${fontStack(d.font)})`);
  if (r.size) out.push(`font-size:${r.size}pt`);
  else if (full) out.push(`font-size:var(--tbl-size, ${d.size}pt)`);
  if ("bold" in r) out.push(`font-weight:${r.bold ? 700 : 400}`);
  else if (full) out.push("font-weight:var(--tbl-b, 400)");
  if ("italic" in r) out.push(`font-style:${r.italic ? "italic" : "normal"}`);
  else if (full) out.push("font-style:var(--tbl-i, normal)");
  if (r.color || full) out.push(`color:${r.color ? `#${r.color}` : "inherit"}`);
  if ("caps" in r || full) out.push(`text-transform:${r.caps ? "uppercase" : "none"}`);
  if ("smallcaps" in r || full) out.push(`font-variant:${r.smallcaps ? "small-caps" : "normal"}`);
  const lines = [];
  if (r.underline) lines.push("underline");
  if (r.strike || r.dstrike) lines.push("line-through");
  if (lines.length || full) out.push(`text-decoration-line:${lines.join(" ") || "none"}`);
  if (r.dstrike) out.push("text-decoration-style:double");
  else if (r.underline) out.push(`text-decoration-style:${{ double: "double", dotted: "dotted", dash: "dashed", wave: "wavy" }[r.underline.style] ?? "solid"}`);
  if (r.underline?.color) out.push(`text-decoration-color:#${r.underline.color}`);
  if (r.highlight) out.push(`background-color:#${HIGHLIGHTS[r.highlight] ?? "FFFF00"}`);
  else if (r.shading) out.push(`background-color:#${r.shading}`);
  if (r.hidden) out.push("opacity:0.5");
  // Superscript and subscript (the note references' styles)
  if (r.script === "super" || r.script === "sub") out.push(`vertical-align:${r.script}`, "font-size:66%", "line-height:0");
  return out;
}

/** CSS for paragraph properties, complete (unset values are the document defaults). */
function paraCss(p, doc) {
  const d = doc.attrs;
  return [
    `margin-left:${(p.indent ?? 0) / 20}pt`,
    `margin-right:${(p.right ?? 0) / 20}pt`,
    `text-indent:${(p.first ?? 0) / 20}pt`,
    // Values the style does not set fall back on the table style's (tables.js), then the defaults
    `margin-top:${p.beforeAuto ? "14pt" : p.before != null ? `${p.before / 20}pt` : "var(--tbl-before, 0pt)"}`,
    `margin-bottom:${p.afterAuto ? "14pt" : p.after != null ? `${p.after / 20}pt` : `var(--tbl-after, ${(d.after ?? 0) / 20}pt)`}`,
    `line-height:${p.line ? lineCss(p.line, p.lineRule ?? "auto") : `var(--tbl-line, ${lineCss(d.line || 240, "auto")})`}`,
    `text-align:${p.align ?? "var(--tbl-align, left)"}`,
  ];
}

/** The style sheet of a document: every paragraph style in use or defined, and character styles. */
export function stylesCss(doc) {
  const def = defaultId(doc);
  const ids = new Set([def]);
  for (const s of stylesOf(doc)) if (s.type === "paragraph") ids.add(s.id);
  const chars = new Set(stylesOf(doc).filter((s) => s.type === "character").map((s) => s.id));
  doc.descendants((node) => {
    if (node.type.name === "paragraph") {
      if (node.attrs.style) ids.add(node.attrs.style);
      return true;
    }
    for (const m of node.marks) if (m.type.name === "cstyle") chars.add(m.attrs.id);
    return false;
  });
  const rules = [];
  for (const id of ids) {
    const { p, r } = resolveParagraph(doc, id);
    const sel = id === def ? `.scribe-text p:not([data-sty]),.scribe-text p[data-sty="${esc(id)}"]` : `.scribe-text p[data-sty="${esc(id)}"]`;
    rules.push(`${sel}{${[...paraCss(p, doc), ...runCss(r, doc, true)].join(";")}}`);
    // Contextual spacing: no space between paragraphs of the same style (PAG-PAR-003)
    if (p.contextual) {
      rules.push(`.scribe-text p[data-sty="${esc(id)}"]+p[data-sty="${esc(id)}"]{margin-top:0}`);
      rules.push(`.scribe-text p[data-sty="${esc(id)}"]:has(+p[data-sty="${esc(id)}"]){margin-bottom:0}`);
    }
  }
  for (const id of chars) {
    const css = runCss(resolveCharacter(doc, id), doc, false);
    if (css.length) rules.push(`.scribe-text [data-cs="${esc(id)}"]{${css.join(";")}}`);
  }
  return rules.join("\n");
}

/** Keeps the generated style sheet in step with the document. */
export function stylesPlugin() {
  let sheet = null;
  let last = "";
  const update = (doc) => {
    sheet ??= Object.assign(document.createElement("style"), { id: "scribe-styles" });
    if (!sheet.isConnected) document.head.append(sheet);
    const css = stylesCss(doc);
    if (css !== last) sheet.textContent = last = css;
  };
  return new Plugin({
    key,
    view(v) {
      update(v.state.doc);
      return {
        update(view, prev) {
          if (view.state.doc !== prev.doc) update(view.state.doc);
        },
        destroy() {
          sheet?.remove();
          sheet = null;
          last = "";
        },
      };
    },
  });
}

/* ---------- changing the definitions ---------- */

/** A built-in style made real for this document; its links point at the document's own ids. */
function realise(doc, b) {
  const idOf = (bid) => {
    if (!bid) return null;
    const bb = BUILTIN.find((x) => x.id === bid);
    const own = bb && stylesOf(doc).find((s) => norm(s.name) === norm(bb.name));
    return own?.id ?? bid;
  };
  let id = b.id;
  for (let i = 2; stylesOf(doc).some((s) => s.id === id); i++) id = `${b.id}${i}`;
  const r = (b.r ?? []).map((m) => (m.type === "font" && m.attrs.family === "@major" ? { type: "font", attrs: { family: doc.attrs.major ?? "Calibri Light" } } : m));
  const out = { ...b, id, basedOn: idOf(b.basedOn), next: idOf(b.next), r, xml: null };
  delete out.latent;
  delete out.default;
  return out;
}

/**
 * Makes sure `ref` (a style object from allStyles) exists in the document: returns
 * {id, styles} where `styles` is the new list when a latent built-in was added (else null).
 */
export function ensureStyle(doc, ref) {
  if (!ref.latent) return { id: ref.id, styles: null };
  const own = stylesOf(doc).find((s) => norm(s.name) === norm(ref.name));
  if (own) return { id: own.id, styles: null };
  // The default style of a document without style definitions needs no entry to be used
  if (ref.id === "Normal" && !(doc.attrs.styles ?? []).length) return { id: "Normal", styles: null };
  const made = realise(doc, ref);
  return { id: made.id, styles: [...(doc.attrs.styles ?? []), made] };
}

/** A new list with one style replaced (its XML dropped, so it is written anew). */
export function withStyle(doc, id, patch) {
  let list = [...(doc.attrs.styles ?? [])];
  let i = list.findIndex((s) => s.id === id && !s.deleted);
  if (i < 0) {
    const b = styleById(doc, id);
    if (!b) return list;
    list.push(realise(doc, b));
    i = list.length - 1;
    id = list[i].id;
  }
  list[i] = { ...list[i], ...patch, xml: null };
  return list;
}

/** A style id from a name: letters and digits, unique in the document. */
export function newStyleId(doc, name) {
  const base = String(name).normalize("NFD").replace(/[^\p{L}\p{N}]/gu, "") || "Stile";
  let id = base;
  for (let i = 1; (doc.attrs.styles ?? []).some((s) => s.id === id) || BUILTIN.some((b) => b.id === id); i++) id = `${base}${i}`;
  return id;
}

/** Is `name` already used by a style (in either language)? */
export function nameTaken(doc, name, except = null) {
  const n = norm(name);
  return allStyles(doc).some((s) => s.id !== except && (norm(s.name) === n || norm(styleLabel(s)) === n));
}

/** Finds a style by what the user typed: its name or its label. */
export function findStyle(doc, typed) {
  const n = norm(typed);
  return allStyles(doc).find((s) => norm(styleLabel(s)) === n || norm(s.name) === n || norm(s.id) === n) ?? null;
}

/** A readable summary of a style's formatting (Modify Style dialog). */
export function describe(doc, st) {
  if (!st) return "";
  const parts = [];
  const r = marksToProps(st.r ?? [], {}, doc);
  if (r.font) parts.push(r.font);
  if (r.size) parts.push(`${String(r.size).replace(".", ",")} pt`);
  if (r.bold) parts.push(t("fmt.bold"));
  if (r.bold === false) parts.push(t("scribe.sty.d.notbold"));
  if (r.italic) parts.push(t("fmt.italic"));
  if (r.underline) parts.push(t("fmt.underline"));
  if (r.color) parts.push(`${t("fmt.color.tip")} #${r.color}`);
  if (r.caps) parts.push(t("scribe.fd.caps"));
  if (r.smallcaps) parts.push(t("scribe.fd.smallcaps"));
  const p = st.p ?? {};
  const cm = (tw) => `${(tw / 567).toFixed(2).replace(/\.?0+$/, "").replace(".", ",")} cm`;
  if (p.align) parts.push(t(`scribe.pd.align.${p.align}`));
  if (p.indent) parts.push(`${t("scribe.pd.left")} ${cm(p.indent)}`);
  if (p.right) parts.push(`${t("scribe.pd.right")} ${cm(p.right)}`);
  if (p.first > 0) parts.push(`${t("scribe.pd.special.first")} ${cm(p.first)}`);
  if (p.first < 0) parts.push(`${t("scribe.pd.special.hanging")} ${cm(-p.first)}`);
  if (p.before !== undefined && p.before !== null) parts.push(`${t("scribe.pd.before")} ${p.before / 20} pt`);
  if (p.after !== undefined && p.after !== null) parts.push(`${t("scribe.pd.after")} ${p.after / 20} pt`);
  if (p.line) parts.push(`${t("scribe.pd.line")} ${p.lineRule === "auto" || !p.lineRule ? (p.line / 240).toFixed(2).replace(/\.?0+$/, "").replace(".", ",") : `${p.line / 20} pt`}`);
  if (p.keepNext) parts.push(t("scribe.pd.keepNext"));
  if (p.keepLines) parts.push(t("scribe.pd.keepLines"));
  if (p.outline !== undefined && p.outline !== null) parts.push(t("scribe.pd.outline.level", { n: p.outline + 1 }));
  const based = st.basedOn ? styleById(doc, st.basedOn) : null;
  const head = parts.length ? parts.join(", ") : t("scribe.sty.d.nothing");
  const tail = [];
  if (based) tail.push(t("scribe.sty.d.based", { name: styleLabel(based) }));
  if (st.type === "paragraph" && st.next && st.next !== st.id) tail.push(t("scribe.sty.d.next", { name: styleLabel(styleById(doc, st.next)) }));
  return [head, ...tail].join(" · ");
}
