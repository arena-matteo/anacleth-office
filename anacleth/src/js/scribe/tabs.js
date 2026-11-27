// Anacleth Scribe: tab stops and leaders (PAG-PAR-006). CSS only knows equal tab widths, so
// every tab character gets its own box whose width is measured after each layout: from where
// the tab starts to the next stop of its paragraph (custom stops: left, center, right,
// decimal; then the document's default stops). Leaders fill the box (dots, hyphens, line).
// Positions are measured from the text's left edge, as the file format does.
// The widths live in a style sheet of their own (rules on data-tab="n"): changing the
// editor's elements directly would make ProseMirror redraw them and lose the widths.
import { Plugin, PluginKey } from "../../vendor/prosemirror-state/index.js";
import { Decoration, DecorationSet } from "../../vendor/prosemirror-view/index.js";
import { effectiveParagraph } from "./lists.js";

const key = new PluginKey("tabs");
const PX_TWIPS = 15; // 1 CSS px = 0.75 pt = 15 twips

const LEADER_CSS = {
  dot: "background: radial-gradient(circle, currentColor 0.055em, transparent 0.07em) left bottom 0.12em / 0.32em 0.32em repeat-x",
  middleDot: "background: radial-gradient(circle, currentColor 0.055em, transparent 0.07em) left center / 0.32em 0.32em repeat-x",
  hyphen: "background: linear-gradient(90deg, currentColor 55%, transparent 0) left 0 bottom 0.3em / 0.45em 0.07em repeat-x",
  underscore: "background: linear-gradient(currentColor, currentColor) left bottom 0.05em / 100% 0.07em no-repeat",
  heavy: "background: linear-gradient(currentColor, currentColor) left bottom 0.05em / 100% 0.14em no-repeat",
};

let sheet = null;
function rules() {
  if (!sheet) {
    const style = document.createElement("style");
    style.id = "scribe-tabs";
    document.head.append(style);
    sheet = style.sheet;
  }
  return sheet;
}

function decorate(doc) {
  const decos = [];
  let n = 0;
  doc.descendants((node, pos) => {
    if (!node.isText) return true;
    for (let i = node.text.indexOf("\t"); i >= 0; i = node.text.indexOf("\t", i + 1)) {
      decos.push(Decoration.inline(pos + i, pos + i + 1, { class: "pm-tabc", "data-tab": String(n++) }));
    }
    return false;
  });
  return DecorationSet.create(doc, decos);
}

/** Width of the text after `span` up to the next tab of its paragraph (or up to `stop`, a character). */
function segmentWidth(span, para, stopChars = null) {
  const range = document.createRange();
  range.setStartAfter(span);
  const tabs = [...para.querySelectorAll(".pm-tabc")];
  const next = tabs[tabs.indexOf(span) + 1];
  if (next) range.setEndBefore(next);
  else range.setEnd(para, para.childNodes.length);
  if (stopChars) {
    // Up to the first decimal separator: walk the text nodes of the range
    const walker = document.createTreeWalker(para, NodeFilter.SHOW_TEXT);
    let started = false;
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      if (!started) {
        if (span.compareDocumentPosition(n) & Node.DOCUMENT_POSITION_FOLLOWING && !span.contains(n)) started = true;
        else continue;
      }
      if (next && next.compareDocumentPosition(n) & Node.DOCUMENT_POSITION_FOLLOWING) break;
      const i = n.data.search(stopChars);
      if (i >= 0) {
        range.setEnd(n, i);
        break;
      }
    }
  }
  const w = range.getBoundingClientRect().width;
  range.detach?.();
  return w;
}

/** Sets the width of every tab box. `scale` converts screen pixels to layout pixels (zoom). */
function layout(view) {
  const root = view.dom;
  const css = rules();
  while (css.cssRules.length) css.deleteRule(0);
  const spans = root.querySelectorAll(".pm-tabc[data-tab]");
  if (!spans.length) return;
  const box = root.getBoundingClientRect();
  const scale = root.offsetWidth ? box.width / root.offsetWidth : 1;
  const interval = view.state.doc.attrs.tab || 709;
  for (const span of spans) {
    const para = span.closest("p");
    if (!para) continue;
    // The paragraph's stops and indents: its style's, its list level's and its own
    let attrs = {};
    try {
      const node = view.state.doc.resolve(view.posAtDOM(para, 0)).parent;
      if (node.type.name === "paragraph") attrs = effectiveParagraph(view.state.doc, node.attrs);
    } catch {
      /* not in the document any more */
    }
    const x = (span.getBoundingClientRect().left - box.left) / scale; // px from the text's left edge
    const here = x * PX_TWIPS;
    const stops = (attrs.tabs ?? []).filter((t) => t.val !== "clear" && t.val !== "bar" && t.val !== "num").map((t) => ({ ...t }));
    // A hanging indent is a stop of its own
    if ((attrs.first ?? 0) < 0 && attrs.indent) stops.push({ pos: attrs.indent, val: "left", leader: "none" });
    // Positions are measured from the text's left edge, the paragraph's indent included in x
    stops.sort((a, b) => a.pos - b.pos);
    let stop = stops.find((t) => t.pos > here + 2);
    if (!stop) {
      // Default stops: every interval, after the last custom stop
      const from = Math.max(here, stops.length ? stops[stops.length - 1].pos : 0);
      stop = { pos: (Math.floor(from / interval) + 1) * interval, val: "left", leader: "none" };
    }
    const stopPx = stop.pos / PX_TWIPS;
    let width = stopPx - x;
    if (stop.val === "right" || stop.val === "end") width -= segmentWidth(span, para);
    else if (stop.val === "center") width -= segmentWidth(span, para) / 2;
    else if (stop.val === "decimal") width -= segmentWidth(span, para, /[.,]/);
    const leader = LEADER_CSS[stop.leader] ? `;${LEADER_CSS[stop.leader]}` : "";
    css.insertRule(`.scribe-text .pm-tabc[data-tab="${span.dataset.tab}"]{width:${Math.max(1, width).toFixed(2)}px${leader}}`, css.cssRules.length);
  }
}

export function tabsPlugin() {
  // A timer rather than an animation frame: frames do not run in hidden or headless pages,
  // and the layout must be right before anything measures or prints it.
  let timer = 0;
  const schedule = (view) => {
    clearTimeout(timer);
    timer = setTimeout(() => layout(view), 0);
  };
  return new Plugin({
    key,
    state: {
      init: (_c, state) => decorate(state.doc),
      apply: (tr, set, _old, state) => (tr.docChanged ? decorate(state.doc) : set),
    },
    props: { decorations: (state) => key.getState(state) },
    view(view) {
      schedule(view);
      const ro = new ResizeObserver(() => schedule(view));
      ro.observe(view.dom);
      return {
        update(v, prev) {
          if (v.state.doc !== prev.doc) schedule(v);
        },
        destroy() {
          ro.disconnect();
          clearTimeout(timer);
        },
      };
    },
  });
}
