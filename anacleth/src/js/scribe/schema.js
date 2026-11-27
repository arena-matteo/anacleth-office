// Anacleth Scribe: the document model (PAG-TXT-001). A document is a list of paragraphs; a
// paragraph holds text runs and line breaks. Character formatting is kept as marks on the
// text (PAG-TXT-007..010), paragraph formatting as attributes (PAG-PAR-001/002).
// Units follow the .docx file (stage 7b): sizes in points, indents in twips (1/20 pt),
// colours as "RRGGBB", highlight as one of the file's named colours.
import { Schema } from "../../vendor/prosemirror-model/index.js";
import { t } from "../i18n.js";
import { fontStack } from "../ui.js";
import { EMU_PX, attrsOfElement, buildImage, loadMedia, mediaUrl } from "./imgdom.js";

/** Defaults of a new document (PAG-STY-002): Calibri 11 pt, 8 pt after, line 1.08. A file
 *  brings its own (the doc node's attributes) until styles arrive in stage 7d. */
export const DEFAULT_FONT = "Calibri";
export const DEFAULT_SIZE = 11;
/** One indent step (Ctrl+M) and the default tab stop: 1.25 cm in twips. */
export const INDENT_STEP = 709;

/** Highlight colours a .docx can store (w:highlight), in the order of the reference's menu. */
export const HIGHLIGHTS = {
  yellow: "FFFF00", green: "00FF00", cyan: "00FFFF", magenta: "FF00FF", blue: "0000FF",
  red: "FF0000", darkBlue: "000080", darkCyan: "008080", darkGreen: "008000", darkMagenta: "800080",
  darkRed: "800000", darkYellow: "808000", darkGray: "808080", lightGray: "C0C0C0", black: "000000",
};

export const UNDERLINES = ["single", "double", "thick", "dotted", "dash", "wave", "words"];
/** Character properties that are on or off; a mark with `off` turns off what a style turns on. */
export const TOGGLES = ["bold", "italic", "strike", "dstrike", "caps", "smallcaps", "hidden"];

/** Kinds of kept content that are invisible markers (as in files/docx.rs). */
export const HIDDEN = ["bookmark", "comment-range", "field-code", "perm"];
/** Labels of kept content (tooltips, empty placeholders, the status message). */
export const OPAQUE_LABEL = {
  table: "scribe.kept.table", image: "scribe.kept.image", object: "scribe.kept.object", field: "scribe.kept.field",
  note: "scribe.kept.note", comment: "scribe.kept.comment", control: "scribe.kept.control", equation: "scribe.kept.equation",
  insertion: "scribe.kept.insertion", deletion: "scribe.kept.deletion", revision: "scribe.kept.revision", break: "scribe.kept.break", symbol: "scribe.kept.symbol",
  other: "scribe.kept.other",
};

/* ---------- reading pasted HTML ---------- */

let probe = null;
/** Any CSS colour → "RRGGBB" (null for transparent or unreadable). */
export function cssHex(value) {
  if (!value || /^(transparent|inherit|initial|currentcolor|windowtext)$/i.test(value.trim())) return null;
  probe ??= document.createElement("canvas").getContext("2d");
  probe.fillStyle = "#010203";
  probe.fillStyle = value;
  const v = probe.fillStyle;
  if (v === "#010203" && !/^#?010203$/i.test(value.trim())) return null;
  if (v.startsWith("#")) return v.slice(1).toUpperCase();
  const m = v.match(/rgba?\(([\d.]+),\s*([\d.]+),\s*([\d.]+)(?:,\s*([\d.]+))?/);
  if (!m || (m[4] !== undefined && Number(m[4]) === 0)) return null;
  return [m[1], m[2], m[3]].map((x) => Math.round(Number(x)).toString(16).padStart(2, "0")).join("").toUpperCase();
}

/** CSS font size → points (absolute units only; relative sizes are left to the paragraph). */
export function cssPt(value) {
  const m = String(value).trim().match(/^([\d.]+)(pt|px|pc|in|cm|mm)$/i);
  if (!m) return null;
  const n = Number(m[1]);
  const pt = { pt: n, px: n * 0.75, pc: n * 12, in: n * 72, cm: (n * 72) / 2.54, mm: (n * 72) / 25.4 }[m[2].toLowerCase()];
  return pt >= 1 && pt <= 1638 ? Math.round(pt * 2) / 2 : null;
}

/** First family of a CSS font-family list, without quotes; generic families are dropped. */
export function cssFamily(value) {
  const first = String(value).split(",")[0].trim().replace(/^["']|["']$/g, "");
  if (!first || /^(serif|sans-serif|monospace|cursive|fantasy|system-ui|inherit|initial)$/i.test(first)) return null;
  return first;
}

/** CSS line-height of a paragraph's line spacing (auto: × the font's normal line, about 1.22 em). */
export function lineCss(line, rule) {
  if (rule === "exact") return `${line / 20}pt`;
  if (rule === "atLeast") return `max(1.22em, ${line / 20}pt)`;
  return ((line / 240) * 1.22).toFixed(3);
}

const hexToName = (hex) => Object.keys(HIGHLIGHTS).find((k) => HIGHLIGHTS[k] === hex) ?? null;
const twipsOfCss = (v) => {
  const pt = cssPt(v);
  return pt ? Math.round(pt * 20) : null;
};

/** The text's look from the document defaults (font, size, spacing after, line spacing). */
export function docTextStyle(a) {
  // Line spacing "multiple": the font's normal line (about 1.22 em for Calibri/Carlito) × line/240
  const line = ((a.line || 240) / 240) * 1.22;
  return `font-family:${fontStack(a.font)};font-size:${a.size}pt;line-height:${line.toFixed(3)};--para-after:${(a.after ?? 0) / 20}pt;tab-size:${(a.tab || 709) / 20}pt`;
}

/* ---------- schema ---------- */

const ALIGNS = ["left", "center", "right", "justify"];

export const schema = new Schema({
  nodes: {
    doc: {
      content: "block+",
      // Document defaults; `major` is the theme's heading font; `styles` and `numbering` are the
      // file's style and list definitions (src-tauri/src/files/docx_styles.rs, styles.js, lists.js).
      attrs: {
        font: { default: DEFAULT_FONT }, size: { default: DEFAULT_SIZE }, after: { default: 160 }, line: { default: 259 }, tab: { default: 709 },
        major: { default: null }, styles: { default: null }, numbering: { default: null },
        // Page layout (stage 7e, files/docx_sections.rs): the final section's properties, the
        // header and footer parts by relationship id, different odd and even pages
        sect: { default: null }, hf: { default: null }, evenOdd: { default: false },
        // The Word version the file is laid out for (15 = 2013 and later; tables, tables.js)
        compat: { default: null },
        // Footnotes and endnotes (stage 7h, files/docx_notes.rs, notes.js)
        notes: { default: null },
      },
    },
    paragraph: {
      group: "block",
      content: "inline*",
      // Direct paragraph formatting (PAG-PAR-001..006); null = not set (document default).
      // Lengths in twips; line in 240ths of a line ("auto") or twips ("exact", "atLeast");
      // first > 0 first-line indent, < 0 hanging; tabs [{pos, val, leader}].
      attrs: {
        // Paragraph style id (null: the default style) and list membership {id, lvl} (PAG-STY, PAG-LST)
        style: { default: null },
        num: { default: null },
        align: { default: null },
        indent: { default: null },
        right: { default: null },
        first: { default: null },
        before: { default: null },
        after: { default: null },
        beforeAuto: { default: null },
        afterAuto: { default: null },
        line: { default: null },
        lineRule: { default: null },
        contextual: { default: null },
        keepNext: { default: null },
        keepLines: { default: null },
        pageBreakBefore: { default: null },
        widowControl: { default: null },
        noLineNumbers: { default: null },
        noHyphen: { default: null },
        tabs: { default: null },
        outline: { default: null },
        // A paragraph of a table of contents: {id, instr, sdt, title} (files/docx_toc.rs)
        toc: { default: null },
        // Kept from the file as XML until Scribe edits them (PAG-IO-003): other paragraph
        // properties, other indent and spacing attributes, a section break ending here.
        ppr: { default: null },
        ind: { default: null },
        spc: { default: null },
        sect: { default: null },
      },
      parseDOM: [
        {
          tag: "p,h1,h2,h3,h4,h5,h6,li,div,blockquote,dt,dd",
          getAttrs(dom) {
            // Copied inside Scribe: every paragraph property travels with it
            const own = dom.getAttribute("data-p");
            if (own) {
              try {
                return { ...JSON.parse(own), sect: null };
              } catch {
                /* fall through to the CSS */
              }
            }
            const a = (dom.style.textAlign || dom.getAttribute("align") || "").toLowerCase();
            const align = ALIGNS.includes(a) && a !== "left" ? a : a === "end" ? "right" : null;
            const attrs = { align };
            const left = twipsOfCss(dom.style.marginLeft);
            if (left) attrs.indent = left;
            const first = twipsOfCss(dom.style.textIndent) ?? (dom.style.textIndent.startsWith("-") ? -twipsOfCss(dom.style.textIndent.slice(1)) : null);
            if (first) attrs.first = first;
            return attrs;
          },
        },
      ],
      toDOM(node) {
        const a = node.attrs;
        const style = [];
        if (a.align) style.push(`text-align:${a.align}`);
        if (a.indent) style.push(`margin-left:${a.indent / 20}pt`);
        if (a.right) style.push(`margin-right:${a.right / 20}pt`);
        if (a.first) style.push(`text-indent:${a.first / 20}pt`);
        if (a.beforeAuto) style.push("margin-top:14pt");
        else if (a.before !== null) style.push(`margin-top:${a.before / 20}pt`);
        if (a.afterAuto) style.push("margin-bottom:14pt");
        else if (a.after !== null) style.push(`margin-bottom:${a.after / 20}pt`);
        if (a.line) style.push(`line-height:${lineCss(a.line, a.lineRule)}`);
        const attrs = {};
        if (style.length) attrs.style = style.join(";");
        if (a.style) attrs["data-sty"] = a.style;
        const cls = [];
        if (a.keepNext || a.keepLines || a.pageBreakBefore) cls.push("pm-keep");
        if (a.pageBreakBefore) cls.push("pm-pbb");
        if (cls.length) attrs.class = cls.join(" ");
        const own = {};
        for (const [k, v] of Object.entries(a)) if (v !== null && k !== "sect") own[k] = v;
        if (Object.keys(own).length) attrs["data-p"] = JSON.stringify(own);
        return ["p", attrs, 0];
      },
    },
    text: { group: "inline" },
    hard_break: {
      inline: true,
      group: "inline",
      selectable: false,
      parseDOM: [{ tag: "br" }],
      toDOM: () => ["br"],
    },
    // Page or column break (PAG-LAY-002): what follows starts on the next page
    page_break: {
      inline: true,
      group: "inline",
      atom: true,
      selectable: false,
      attrs: { kind: { default: "page" } },
      leafText: () => "\n",
      parseDOM: [{ tag: "span.pm-pbreak", getAttrs: (dom) => ({ kind: dom.getAttribute("data-kind") === "column" ? "column" : "page" }) }],
      toDOM: (node) => ["span", { class: "pm-pbreak", "data-kind": node.attrs.kind, "data-label": t(node.attrs.kind === "column" ? "scribe.break.column" : "scribe.break.page"), contenteditable: "false" }],
    },
    // A field the page layout fills in: PAGE, NUMPAGES, SECTIONPAGES (PAG-LAY-011)
    field: {
      inline: true,
      group: "inline",
      atom: true,
      // lock: never updated (w:fldLock); the code shows instead of the result with Alt+F9
      attrs: { instr: { default: "PAGE" }, result: { default: "" }, lock: { default: false } },
      leafText: (node) => node.attrs.result,
      parseDOM: [{ tag: "span.pm-field", getAttrs: (dom) => ({ instr: dom.getAttribute("data-instr") || "PAGE", result: dom.textContent, lock: dom.hasAttribute("data-lock") }) }],
      toDOM: (node) => {
        const name = node.attrs.instr.trim().split(/\s+/)[0].toUpperCase();
        const page = ["PAGE", "NUMPAGES", "SECTIONPAGES"].includes(name);
        return ["span", { class: "pm-field", "data-instr": node.attrs.instr, "data-code": `{ ${node.attrs.instr.trim()} }`, ...(node.attrs.lock ? { "data-lock": "1" } : {}), contenteditable: "false" }, ["span", { class: "pm-field-r" }, node.attrs.result || (page ? "1" : "")]];
      },
    },
    // Footnotes and endnotes (stage 7h, notes.js): the reference in the text, numbered by the
    // notes plugin (data-n); `custom`: a mark the text after it gives (w:customMarkFollows)
    note_ref: {
      inline: true,
      group: "inline",
      atom: true,
      attrs: { kind: { default: "foot" }, id: { default: "1" }, custom: { default: false } },
      leafText: () => "",
      parseDOM: [{ tag: "span.pm-noteref", getAttrs: (dom) => ({ kind: dom.dataset.kind === "end" ? "end" : "foot", id: dom.dataset.id || "1", custom: dom.dataset.custom === "1" }) }],
      toDOM: (node) => ["span", { class: "pm-noteref", "data-kind": node.attrs.kind, "data-id": String(node.attrs.id), ...(node.attrs.custom ? { "data-custom": "1" } : {}), contenteditable: "false" }],
    },
    // The note's own number at the start of its text
    note_mark: {
      inline: true,
      group: "inline",
      atom: true,
      attrs: { kind: { default: "foot" } },
      leafText: () => "",
      parseDOM: [{ tag: "span.pm-notemark", getAttrs: (dom) => ({ kind: dom.dataset.kind === "end" ? "end" : "foot" }) }],
      toDOM: (node) => ["span", { class: "pm-notemark", "data-kind": node.attrs.kind, contenteditable: "false" }],
    },
    // Content kept as it is in the file (PAG-IO-003): pictures, fields, bookmarks, revisions…
    // It can be deleted, moved and copied, not edited. Some kinds are invisible markers.
    opaque: {
      inline: true,
      group: "inline",
      atom: true,
      // `size` [cx, cy] in EMU and `media` (a picture part): drawings shown at their size
      attrs: { xml: {}, kind: { default: "other" }, text: { default: "" }, size: { default: null }, media: { default: null } },
      leafText: (node) => (HIDDEN.includes(node.attrs.kind) || node.attrs.kind === "deletion" ? "" : node.attrs.text),
      parseDOM: [
        {
          tag: "span[data-opaque]",
          getAttrs: (dom) => {
            let size = null;
            try {
              size = JSON.parse(dom.getAttribute("data-size") || "null");
            } catch {}
            return { xml: dom.getAttribute("data-opaque"), kind: dom.getAttribute("data-kind") || "other", text: dom.getAttribute("data-text") || "", size, media: dom.getAttribute("data-media-part") || null };
          },
        },
      ],
      toDOM(node) {
        const { kind, text, xml, size, media } = node.attrs;
        const attrs = { "data-opaque": xml, "data-kind": kind, "data-text": text, class: `opaque opaque-${kind}`, contenteditable: "false" };
        if (HIDDEN.includes(kind)) return ["span", { ...attrs, class: "opaque opaque-hidden" }];
        if (size) {
          // A drawing kept as it is, at its size (its picture when it has one)
          const box = document.createElement("span");
          for (const [k, v] of Object.entries(attrs)) box.setAttribute(k, v);
          box.className = "opaque opaque-sized";
          box.setAttribute("data-size", JSON.stringify(size));
          box.title = `${t("scribe.kept.image")} · ${t("scribe.kept.readonly")}`;
          box.style.width = `${size[0] / EMU_PX}px`;
          box.style.height = `${size[1] / EMU_PX}px`;
          if (media) {
            box.setAttribute("data-media-part", media);
            const img = document.createElement("img");
            img.dataset.media = media;
            img.draggable = false;
            const url = mediaUrl(media);
            if (url) img.src = url;
            else loadMedia(media);
            box.append(img);
          }
          return box;
        }
        const label = OPAQUE_LABEL[kind];
        if (label && !text) return ["span", { ...attrs, title: t(label) }, t(label)];
        return ["span", { ...attrs, title: t(label ?? "scribe.kept.other") }, text || "◆"];
      },
    },
    // Pictures (stage 7g, files/docx_images.rs): `media` names the picture part, `svg` its SVG
    // version; size cx/cy, offsets and distances in EMU; rot in 60000ths of a degree; crop
    // [l, t, r, b] in thousandths of a percent; wrap inline | square | tight | through |
    // topBottom | behind | front; posH/posV {rel, align, off}; `graphic` and `kept` hold the
    // file's XML the editor does not change. `pending`: a pasted picture not stored yet.
    image: {
      inline: true,
      group: "inline",
      atom: true,
      draggable: true,
      attrs: {
        media: { default: null }, svg: { default: null }, cx: { default: 952500 }, cy: { default: 952500 }, wrap: { default: "inline" }, side: { default: "bothSides" },
        dist: { default: null }, posH: { default: null }, posV: { default: null }, rot: { default: 0 }, flipH: { default: false }, flipV: { default: false },
        crop: { default: null }, descr: { default: "" }, title: { default: "" }, name: { default: "" }, docId: { default: null }, decorative: { default: false },
        graphic: { default: null }, kept: { default: null }, ox: { default: null }, oy: { default: null }, pending: { default: null },
      },
      leafText: () => "",
      parseDOM: [
        { tag: "span[data-img]", getAttrs: attrsOfElement },
        {
          // Pictures in pasted HTML: those carried in the page (data: URLs) are stored
          tag: "img[src]",
          getAttrs(dom) {
            const src = dom.getAttribute("src") || "";
            if (!/^data:image\//i.test(src)) return false;
            const w = Number(dom.getAttribute("width")) || dom.naturalWidth || 200;
            const h = Number(dom.getAttribute("height")) || dom.naturalHeight || 150;
            return { pending: src, cx: Math.round(w * EMU_PX), cy: Math.round(h * EMU_PX), descr: dom.getAttribute("alt") || "" };
          },
        },
      ],
      toDOM: (node) => buildImage(node.attrs, false),
    },
    // Tables (stage 7f, files/docx_tables.rs): table > table_row > table_cell > blocks. Lengths in
    // twips; `grid` holds the column widths; borders {top, left, bottom, right, insideH, insideV}
    // of {val, sz (eighths of a point), color, space, x}; shading {fill, raw}. `tblpr`, `trpr`,
    // `tcpr` and `ex` keep the file's other properties as XML. The look (style, borders,
    // shading) is drawn by tables.js; the column widths by its node view.
    table: {
      group: "block",
      content: "table_row+",
      tableRole: "table",
      isolating: true,
      attrs: {
        style: { default: null }, width: { default: null }, align: { default: null }, indent: { default: null }, layout: { default: null },
        borders: { default: null }, shd: { default: null }, mar: { default: null }, look: { default: null }, grid: { default: [] }, tblpr: { default: null },
      },
      parseDOM: [
        {
          tag: "table",
          getAttrs(dom) {
            const own = dom.getAttribute("data-t");
            if (own) {
              try {
                return JSON.parse(own);
              } catch {
                /* a table from elsewhere */
              }
            }
            // Pasted from another program: column widths from <col>, borders if it has any
            const grid = [...dom.querySelectorAll(":scope > colgroup > col, :scope > col")].map((c) => Math.round((parseFloat(c.getAttribute("width") || c.style.width) || 0) * 15)).filter((w) => w > 0);
            const bordered = Number(dom.getAttribute("border")) > 0 || [...dom.querySelectorAll("td,th")].slice(0, 4).some((c) => parseFloat(c.style.borderTopWidth || c.style.borderWidth) > 0 || /solid|double/.test(c.style.borderStyle || c.style.border || ""));
            const line = { val: "single", sz: 4, color: "auto", space: 0, x: null };
            return { grid, borders: bordered ? { top: line, left: line, bottom: line, right: line, insideH: line, insideV: line } : null };
          },
        },
      ],
      toDOM(node) {
        const a = node.attrs;
        return ["table", { class: "pm-table", "data-t": JSON.stringify(a) }, ["colgroup", ...(a.grid ?? []).map((w) => ["col", { style: `width:${w / 15}px` }])], ["tbody", 0]];
      },
    },
    table_row: {
      content: "table_cell+",
      tableRole: "row",
      attrs: { height: { default: null }, hRule: { default: null }, header: { default: null }, cantSplit: { default: null }, trpr: { default: null }, ex: { default: null } },
      parseDOM: [
        {
          tag: "tr",
          getAttrs(dom) {
            try {
              return JSON.parse(dom.getAttribute("data-r") || "{}");
            } catch {
              return {};
            }
          },
        },
      ],
      toDOM(node) {
        const a = node.attrs;
        const own = Object.fromEntries(Object.entries(a).filter(([, v]) => v !== null));
        const attrs = Object.keys(own).length ? { "data-r": JSON.stringify(own) } : {};
        if (a.height) attrs.style = `height:${a.height / 15}px`;
        return ["tr", attrs, 0];
      },
    },
    table_cell: {
      content: "block+",
      tableRole: "cell",
      isolating: true,
      attrs: {
        colspan: { default: 1 }, rowspan: { default: 1 }, colwidth: { default: null }, width: { default: null }, valign: { default: null },
        shd: { default: null }, borders: { default: null }, mar: { default: null }, noWrap: { default: null }, tcpr: { default: null },
      },
      parseDOM: [
        {
          tag: "td,th",
          getAttrs(dom) {
            const span = (k) => Math.max(1, Number(dom.getAttribute(k)) || 1);
            let own = {};
            try {
              own = JSON.parse(dom.getAttribute("data-c") || "{}");
            } catch {
              own = {};
            }
            const out = { ...own, colspan: span("colspan"), rowspan: span("rowspan") };
            if (!dom.getAttribute("data-c")) {
              const fill = cssHex(dom.style.backgroundColor || dom.getAttribute("bgcolor"));
              if (fill && fill !== "FFFFFF") out.shd = { fill, raw: null };
              const va = (dom.style.verticalAlign || dom.getAttribute("valign") || "").toLowerCase();
              if (va === "middle" || va === "center") out.valign = "center";
              else if (va === "bottom") out.valign = "bottom";
            }
            return out;
          },
        },
      ],
      toDOM(node) {
        const a = node.attrs;
        const own = Object.fromEntries(Object.entries(a).filter(([k, v]) => v !== null && !["colspan", "rowspan", "colwidth"].includes(k)));
        const attrs = {};
        if (a.colspan > 1) attrs.colspan = a.colspan;
        if (a.rowspan > 1) attrs.rowspan = a.rowspan;
        if (Object.keys(own).length) attrs["data-c"] = JSON.stringify(own);
        if (a.shd?.fill) attrs.style = `background-color:#${a.shd.fill}`;
        return ["td", attrs, 0];
      },
    },
    opaque_block: {
      group: "block",
      atom: true,
      selectable: true,
      attrs: { xml: {}, kind: { default: "other" }, text: { default: "" }, rows: { default: null } },
      leafText: (node) => node.attrs.text,
      parseDOM: [
        {
          tag: "div[data-opaque-block]",
          getAttrs: (dom) => ({
            xml: dom.getAttribute("data-opaque-block"),
            kind: dom.getAttribute("data-kind") || "other",
            text: dom.getAttribute("data-text") || "",
            rows: JSON.parse(dom.getAttribute("data-rows") || "null"),
          }),
        },
      ],
      toDOM(node) {
        const { kind, text, xml, rows } = node.attrs;
        const attrs = { "data-opaque-block": xml, "data-kind": kind, "data-text": text, class: `opaque-block opaque-block-${kind}`, contenteditable: "false" };
        if (rows) attrs["data-rows"] = JSON.stringify(rows);
        const head = ["div", { class: "opaque-label" }, `${t(OPAQUE_LABEL[kind] ?? "scribe.kept.other")} · ${t("scribe.kept.readonly")}`];
        if (rows?.length) {
          const width = Math.max(...rows.map((r) => r.length));
          const trs = rows.map((r) => ["tr", ...Array.from({ length: width }, (_, i) => ["td", r[i] ?? ""])]);
          return ["div", attrs, head, ["table", ["tbody", ...trs]]];
        }
        return ["div", attrs, head, ["div", { class: "opaque-text" }, text]];
      },
    },
  },
  marks: {
    // A hyperlink (PAG-REF-009 editing arrives in 7h): `xml` keeps the file's attributes.
    link: {
      // tooltip: the ScreenTip (w:tooltip); xml: the file's attributes, null once edited
      attrs: { href: { default: "" }, xml: { default: null }, tooltip: { default: null } },
      inclusive: false,
      parseDOM: [{ tag: "a[href]", getAttrs: (dom) => ({ href: dom.getAttribute("href"), xml: dom.getAttribute("data-xml"), tooltip: dom.getAttribute("data-tooltip") }) }],
      toDOM: (m) => ["a", { href: m.attrs.href, class: "pm-link", ...(m.attrs.xml ? { "data-xml": m.attrs.xml } : {}), ...(m.attrs.tooltip ? { "data-tooltip": m.attrs.tooltip } : {}) }, 0],
    },
    // Run properties Scribe does not edit yet (character style, language, …), kept as XML.
    rpr: {
      attrs: { xml: {} },
      parseDOM: [{ tag: "span[data-rpr]", getAttrs: (dom) => ({ xml: dom.getAttribute("data-rpr") }) }],
      toDOM: (m) => ["span", { "data-rpr": m.attrs.xml }, 0],
    },
    // Character style (w:rStyle): its look comes from the style sheet (styles.js)
    cstyle: {
      attrs: { id: {} },
      parseDOM: [{ tag: "span[data-cs]", getAttrs: (dom) => ({ id: dom.getAttribute("data-cs") }) }],
      toDOM: (m) => ["span", { "data-cs": m.attrs.id }, 0],
    },
    bold: {
      // off: explicitly not bold, where a style makes the text bold (w:b w:val="0")
      attrs: { off: { default: false } },
      parseDOM: [
        { tag: "strong" },
        // Google Docs wraps everything in <b style="font-weight:normal">
        { tag: "b", getAttrs: (dom) => dom.style.fontWeight !== "normal" && null },
        { style: "font-weight=400", clearMark: (m) => m.type.name === "bold" },
        { style: "font-weight", getAttrs: (v) => /^(bold(er)?|[6-9]\d\d)$/.test(v) && null },
      ],
      toDOM: (m) => (m.attrs.off ? ["span", { class: "pm-off-b" }, 0] : ["strong", 0]),
    },
    italic: {
      attrs: { off: { default: false } },
      parseDOM: [
        { tag: "i" },
        { tag: "em" },
        { style: "font-style=normal", clearMark: (m) => m.type.name === "italic" },
        { style: "font-style=italic" },
      ],
      toDOM: (m) => (m.attrs.off ? ["span", { class: "pm-off-i" }, 0] : ["em", 0]),
    },
    underline: {
      attrs: { style: { default: "single" }, color: { default: null }, raw: { default: null } },
      parseDOM: [
        { tag: "u" },
        {
          style: "text-decoration",
          getAttrs: (v) => (/underline/.test(v) ? { style: /double/.test(v) ? "double" : /dotted/.test(v) ? "dotted" : /dashed/.test(v) ? "dash" : /wavy/.test(v) ? "wave" : "single" } : false),
        },
        { style: "text-decoration-line", getAttrs: (v) => (/underline/.test(v) ? {} : false) },
      ],
      toDOM: (m) => ["u", { "data-u": m.attrs.style, ...(m.attrs.color ? { style: `text-decoration-color:#${m.attrs.color}` } : {}) }, 0],
    },
    strike: {
      attrs: { off: { default: false } },
      parseDOM: [
        { tag: "s" },
        { tag: "strike" },
        { style: "text-decoration", getAttrs: (v) => /line-through/.test(v) && null },
        { style: "text-decoration-line", getAttrs: (v) => /line-through/.test(v) && null },
      ],
      toDOM: (m) => (m.attrs.off ? ["span", { class: "pm-off-s" }, 0] : ["s", 0]),
    },
    // Font dialog effects (PAG-TXT-009/011)
    dstrike: {
      attrs: { off: { default: false } },
      parseDOM: [{ tag: "s.dstrike" }],
      toDOM: (m) => (m.attrs.off ? ["span", { class: "pm-off-s" }, 0] : ["s", { class: "dstrike" }, 0]),
    },
    caps: {
      attrs: { off: { default: false } },
      parseDOM: [{ style: "text-transform=uppercase" }],
      toDOM: (m) => ["span", { class: m.attrs.off ? "pm-off-caps" : "pm-caps" }, 0],
    },
    smallcaps: {
      attrs: { off: { default: false } },
      parseDOM: [{ style: "font-variant=small-caps" }, { style: "font-variant-caps=small-caps" }],
      toDOM: (m) => ["span", { class: m.attrs.off ? "pm-off-sc" : "pm-smallcaps" }, 0],
    },
    // Hidden text: shown (dotted underline) only with the formatting marks
    hidden: {
      attrs: { off: { default: false } },
      parseDOM: [{ tag: "span.pm-hidden" }],
      toDOM: (m) => ["span", { class: m.attrs.off ? "pm-off-h" : "pm-hidden" }, 0],
    },
    // Character shading (w:shd on the run), any colour
    shading: {
      attrs: { fill: {}, raw: { default: null } },
      parseDOM: [
        { tag: "span[data-shd]", getAttrs: (dom) => ({ fill: dom.getAttribute("data-shd") }) },
        // Pasted backgrounds that are not one of the highlighter's colours
        { style: "background-color", getAttrs: (v) => (cssHex(v) && !hexToName(cssHex(v)) && cssHex(v) !== "FFFFFF" ? { fill: cssHex(v) } : false) },
      ],
      toDOM: (m) => ["span", { "data-shd": m.attrs.fill, style: `background-color:#${m.attrs.fill}` }, 0],
    },
    // Superscript and subscript exclude each other: one mark with the position (PAG-TXT-009).
    script: {
      attrs: { v: { default: "super" } },
      parseDOM: [
        { tag: "sup", getAttrs: () => ({ v: "super" }) },
        { tag: "sub", getAttrs: () => ({ v: "sub" }) },
        { style: "vertical-align", getAttrs: (v) => (v === "super" || v === "sub" ? { v } : false) },
      ],
      toDOM: (m) => [m.attrs.v === "sub" ? "sub" : "sup", 0],
    },
    font: {
      attrs: { family: {}, raw: { default: null } },
      parseDOM: [
        { style: "font-family", getAttrs: (v) => (cssFamily(v) ? { family: cssFamily(v) } : false) },
        { tag: "font[face]", getAttrs: (dom) => (cssFamily(dom.getAttribute("face")) ? { family: cssFamily(dom.getAttribute("face")) } : false) },
      ],
      toDOM: (m) => ["span", { "data-font": m.attrs.family, style: `font-family:${fontStack(m.attrs.family)}` }, 0],
    },
    size: {
      attrs: { pt: {} },
      parseDOM: [{ style: "font-size", getAttrs: (v) => (cssPt(v) ? { pt: cssPt(v) } : false) }],
      toDOM: (m) => ["span", { style: `font-size:${m.attrs.pt}pt` }, 0],
    },
    color: {
      attrs: { hex: {}, raw: { default: null } },
      parseDOM: [
        { style: "color", getAttrs: (v) => (cssHex(v) && cssHex(v) !== "000000" ? { hex: cssHex(v) } : false) },
        { tag: "font[color]", getAttrs: (dom) => (cssHex(dom.getAttribute("color")) ? { hex: cssHex(dom.getAttribute("color")) } : false) },
      ],
      toDOM: (m) => ["span", { style: `color:#${m.attrs.hex}` }, 0],
    },
    // Highlighter (w:highlight): only the named colours; other backgrounds are shading (7c).
    highlight: {
      attrs: { color: { default: "yellow" } },
      parseDOM: [
        { tag: "mark", getAttrs: (dom) => ({ color: hexToName(cssHex(dom.style.backgroundColor)) ?? "yellow" }) },
        { style: "background-color", getAttrs: (v) => (hexToName(cssHex(v)) && hexToName(cssHex(v)) !== "black" ? { color: hexToName(cssHex(v)) } : false) },
        { style: "background", getAttrs: (v) => (hexToName(cssHex(v)) && hexToName(cssHex(v)) !== "black" ? { color: hexToName(cssHex(v)) } : false) },
      ],
      toDOM: (m) => ["mark", { "data-hl": m.attrs.color, style: `background-color:#${HIGHLIGHTS[m.attrs.color] ?? "FFFF00"}` }, 0],
    },
  },
});
