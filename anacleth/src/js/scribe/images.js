// Anacleth Scribe: pictures (stage 7g, PAG-IMG-001/003/004/005/011).
//
// - the node view: the picture with its handles (corners keep the proportions, sides
//   stretch, the round handle rotates; Shift rotates by 15°), moved with the mouse or the
//   arrow keys when it floats;
// - the layout of floating pictures (layoutImages, called by layout.js once the pages are
//   known): a picture with text wrapping is a CSS float whose exclusion shape
//   (shape-outside) is the picture's rectangle plus its distances from the text; behind or in
//   front of the text it is placed on the page from its anchor;
// - commands for the ribbon (imageui.js), pasting and dropping pictures.
import { Plugin, PluginKey, NodeSelection } from "../../vendor/prosemirror-state/index.js";
import { logger } from "../log.js";
import { EMU_PX, FLOATING, ON_LAYER, buildImage, extOf, rememberMedia, sizeBox, sizeOf } from "./imgdom.js";

const log = logger("scribe-images");
const key = new PluginKey("images");

let viewOf = () => null;
/** The editor view the commands act on (doc.js sets it: no import cycle). */
export function setImageView(fn) {
  viewOf = fn;
}

/* ---------- selection ---------- */

/** The selected picture: {node, pos} or null. */
export function selectedImage(state) {
  const sel = state?.selection;
  if (sel instanceof NodeSelection && sel.node.type.name === "image") return { node: sel.node, pos: sel.from };
  return null;
}

/** The picture at `pos` (a dialog remembers it: focus going back can move the selection). */
function imageAt(state, pos) {
  if (typeof pos === "number") {
    const n = state?.doc.nodeAt(pos);
    if (n?.type.name === "image") return { node: n, pos };
  }
  return selectedImage(state);
}

/** Changes the selected picture's attributes (one undo step) and keeps it selected. */
export function setImage(patch, view = viewOf(), at = null) {
  const s = imageAt(view?.state, at);
  if (!s) return false;
  const attrs = { ...s.node.attrs, ...(typeof patch === "function" ? patch(s.node.attrs) : patch) };
  const tr = view.state.tr.setNodeMarkup(s.pos, null, attrs);
  tr.setSelection(NodeSelection.create(tr.doc, s.pos));
  view.dispatch(tr.scrollIntoView());
  view.focus();
  return true;
}

/**
 * After a dialog: WebKit moves the selection a moment after the text gets the focus back;
 * the picture is selected again if nothing else happened meanwhile.
 */
export function keepSelected(pos, view = viewOf()) {
  const doc = view?.state.doc;
  const again = () => {
    if (!view || view.state.doc !== doc || selectedImage(view.state)?.pos === pos) return;
    if (view.state.doc.nodeAt(pos)?.type.name !== "image") return;
    view.dispatch(view.state.tr.setSelection(NodeSelection.create(view.state.doc, pos)));
  };
  for (const ms of [50, 150, 400]) setTimeout(again, ms);
}

/* ---------- geometry on the page (filled in by layoutImages) ---------- */

const DEFAULT_DIST = [0, 0, 114300, 114300]; // 0.32 cm left and right, as the reference
const distPx = (a) => (a.dist ?? [0, 0, 0, 0]).map((v) => (v || 0) / EMU_PX);

/** Where the picture is now, from the last layout: {x, y, w, h, bases…} in page coordinates. */
export function geometryOf(pos, view = viewOf()) {
  const dom = view?.nodeDOM(pos);
  return dom?.pmImage?.geo ?? null;
}

/**
 * Text wrapping (PAG-IMG-003). Becoming a floating picture it stays where it is shown
 * (offsets from the column and the paragraph); back in line it loses its position.
 */
export function setWrap(wrap, view = viewOf(), at = null) {
  const s = imageAt(view?.state, at);
  if (!s) return;
  const a = s.node.attrs;
  if (wrap === (a.wrap || "inline")) return;
  const patch = { wrap };
  if (wrap === "inline") {
    Object.assign(patch, { posH: null, posV: null, dist: null });
  } else if ((a.wrap || "inline") === "inline") {
    const dom = view.nodeDOM(s.pos);
    const r = dom?.getBoundingClientRect();
    const pEl = dom?.closest("p");
    const para = pEl?.getBoundingClientRect();
    const sc = scaleOf(dom);
    // The column's left edge: the cell's content, else the paragraph's without its indent
    let colLeft = para ? para.left - (parseFloat(getComputedStyle(pEl).marginLeft) || 0) * sc : 0;
    const td = dom?.closest("td");
    if (td) colLeft = td.getBoundingClientRect().left + (parseFloat(getComputedStyle(td).paddingLeft) || 0) * sc;
    patch.posH = { rel: "column", align: null, off: r ? Math.round(((r.left - colLeft) / sc) * EMU_PX) : 0 };
    patch.posV = { rel: "paragraph", align: null, off: r && para ? Math.round((Math.max(0, r.top - para.top) / sc) * EMU_PX) : 0 };
    patch.dist = DEFAULT_DIST;
  }
  if (ON_LAYER.includes(wrap) && FLOATING.includes(a.wrap)) patch.dist = a.dist;
  setImage(patch, view, s.pos);
  log.debug(`picture wrapping: ${wrap}`);
}

/** Position presets (Picture Format › Position): with square wrapping, on the margins. */
export function setPreset(h, v, view = viewOf()) {
  const s = selectedImage(view?.state);
  if (!s) return;
  const a = s.node.attrs;
  setImage(
    {
      wrap: FLOATING.includes(a.wrap) ? a.wrap : "square",
      posH: { rel: "margin", align: h, off: null },
      posV: { rel: "margin", align: v, off: null },
      dist: a.dist && a.dist.some((x) => x) ? a.dist : DEFAULT_DIST,
    },
    view,
  );
}

/** Rotate by 90° steps or flip (PAG-IMG-005). */
export function rotateBy(deg, view = viewOf()) {
  setImage((a) => ({ rot: (((Math.round((a.rot || 0) / 60000) + deg) % 360) + 360) % 360 * 60000 }), view);
}
export function flip(axis, view = viewOf()) {
  setImage((a) => (axis === "h" ? { flipH: !a.flipH } : { flipV: !a.flipV }), view);
}

/** Back to the size it had when inserted (or its pixel size), no rotation, no crop. */
export async function resetImage(view = viewOf()) {
  const s = selectedImage(view?.state);
  if (!s) return;
  const a = s.node.attrs;
  let { ox, oy } = a;
  if (!ox || !oy) {
    const n = await naturalSize(view.nodeDOM(s.pos)?.querySelector("img"));
    if (n) [ox, oy] = [n.w * EMU_PX, n.h * EMU_PX];
  }
  setImage({ cx: Math.round(ox || a.cx), cy: Math.round(oy || a.cy), rot: 0, flipH: false, flipV: false, crop: null }, view);
}

function naturalSize(img) {
  if (!img) return Promise.resolve(null);
  const done = () => (img.naturalWidth ? { w: img.naturalWidth, h: img.naturalHeight } : null);
  if (img.complete) return Promise.resolve(done());
  return new Promise((res) => {
    img.addEventListener("load", () => res(done()), { once: true });
    img.addEventListener("error", () => res(null), { once: true });
  });
}

/* ---------- inserting ---------- */

/** Inserts a picture at the selection (in line with the text) and selects it. */
export function insertImage(attrs, view = viewOf()) {
  const type = view.state.schema.nodes.image;
  const node = type.create({ ...attrs, ox: attrs.cx, oy: attrs.cy });
  const tr = view.state.tr.replaceSelectionWith(node, false);
  const pos = tr.selection.from - node.nodeSize;
  if (pos >= 0 && tr.doc.nodeAt(pos)?.type === type) tr.setSelection(NodeSelection.create(tr.doc, pos));
  view.dispatch(tr.scrollIntoView());
  view.focus();
}

const blobToDataUrl = (blob) =>
  new Promise((res, rej) => {
    const r = new FileReader();
    r.onload = () => res(r.result);
    r.onerror = () => rej(r.error);
    r.readAsDataURL(blob);
  });

function loadImage(url) {
  return new Promise((res, rej) => {
    const img = new Image();
    img.onload = () => res(img);
    img.onerror = () => rej(new Error("picture not readable"));
    img.src = url;
  });
}

/** A PNG copy of a picture the browser can draw (SVG, WebP, clipboard pixels). */
async function pngOf(img, w, h) {
  const c = document.createElement("canvas");
  c.width = Math.max(1, Math.round(w));
  c.height = Math.max(1, Math.round(h));
  c.getContext("2d").drawImage(img, 0, 0, c.width, c.height);
  return await new Promise((res) => c.toBlob(res, "image/png"));
}

const invoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args);

/**
 * Stores a picture (a file path, or a Blob) in the core and returns the attributes of a new
 * picture node, sized to fit `maxW` pixels. SVG pictures get a PNG copy for older readers;
 * WebP becomes PNG.
 */
export async function preparePicture(source, maxW) {
  let added;
  let blob = null;
  if (typeof source === "string") added = await invoke("scribe_add_image", { path: source, data: null });
  else {
    blob = source;
    added = await invoke("scribe_add_image", { path: null, data: await blobToDataUrl(blob) });
  }
  if (!blob) blob = new Blob([await invoke("scribe_media", { name: added.media })], { type: added.kind === "svg" ? "image/svg+xml" : `image/${added.kind}` });
  const url = rememberMedia(added.media, blob);
  const img = await loadImage(url);
  let w = img.naturalWidth || img.width || 300;
  let h = img.naturalHeight || img.height || 150;
  const attrs = { media: added.media, svg: null };
  if (added.kind === "svg" || added.kind === "webp") {
    // A PNG for the file (the SVG stays as the picture shown and the extension's copy)
    const scale = added.kind === "svg" ? Math.max(1, 2 * Math.min(1, 1600 / Math.max(w, h))) : 1;
    const png = await pngOf(img, w * scale, h * scale);
    const p = await invoke("scribe_add_image", { path: null, data: await blobToDataUrl(png) });
    rememberMedia(p.media, png);
    if (added.kind === "svg") attrs.svg = added.media;
    attrs.media = p.media;
  }
  if (maxW && w > maxW) {
    h = (h * maxW) / w;
    w = maxW;
  }
  attrs.cx = Math.round(w * EMU_PX);
  attrs.cy = Math.round(h * EMU_PX);
  log.info(`picture ready: ${attrs.media}${attrs.svg ? ` (+ ${attrs.svg})` : ""} ${Math.round(w)}×${Math.round(h)} px`);
  return attrs;
}

/** A picture from the system clipboard (screenshots): a PNG Blob, or null. */
export async function clipboardPicture() {
  let bytes;
  try {
    bytes = new Uint8Array(await invoke("scribe_clipboard_image"));
  } catch {
    return null;
  }
  const dv = new DataView(bytes.buffer);
  const w = dv.getUint32(0, true);
  const h = dv.getUint32(4, true);
  if (!w || !h || bytes.length < 8 + w * h * 4) return null;
  const c = document.createElement("canvas");
  c.width = w;
  c.height = h;
  c.getContext("2d").putImageData(new ImageData(new Uint8ClampedArray(bytes.buffer, 8, w * h * 4), w, h), 0, 0);
  return await new Promise((res) => c.toBlob(res, "image/png"));
}

/** Width a picture may take at the cursor (px); the ribbon sets how it is measured. */
let maxWidthAt = () => 600;
export function setMaxWidth(fn) {
  maxWidthAt = fn;
}

/** Messages for the user (the status bar), set by the interface. */
let notice = () => {};
export function setImageNotice(fn) {
  notice = fn;
}

async function insertBlobs(view, blobs) {
  for (const b of blobs) {
    try {
      insertImage(await preparePicture(b, maxWidthAt(view.state)), view);
    } catch (e) {
      log.warn(`picture not inserted: ${e}`);
      notice(String(e));
    }
  }
}

/** Inserts the pictures of files (Insert › Pictures, dropped files). */
export async function insertFiles(paths, view = viewOf()) {
  for (const p of paths) {
    try {
      insertImage(await preparePicture(p, maxWidthAt(view.state)), view);
    } catch (e) {
      log.warn(`picture ${p} not inserted: ${e}`);
      notice(String(e), p);
    }
  }
}

/* ---------- the node view ---------- */

function scaleOf(dom) {
  const box = dom?.querySelector?.(".pm-img-box") ?? dom;
  if (!box || !box.offsetWidth) return 1;
  // offsetWidth ignores the zoom (a transform on the pages); the client rectangle has it
  const r = box.getBoundingClientRect();
  const rot = Math.abs(Math.sin(((viewOfNode(dom)?.node.attrs.rot || 0) / 60000) * (Math.PI / 180)));
  return rot > 0.01 ? Math.hypot(r.width, r.height) / Math.hypot(box.offsetWidth, box.offsetHeight) : r.width / box.offsetWidth;
}
const viewOfNode = (dom) => dom?.closest?.(".pm-img")?.pmImage ?? null;

class ImageView {
  constructor(node, view, getPos) {
    this.node = node;
    this.view = view;
    this.getPos = getPos;
    this.dom = buildImage(node.attrs, true);
    this.dom.pmImage = this;
    this.geo = null;
    // The handles: the editor does not see these events (stopEvent)
    this.dom.addEventListener("mousedown", (e) => {
      const handle = e.target.closest?.(".pm-h");
      if (!handle || e.button !== 0 || !this.dom.classList.contains("pm-img-sel")) return;
      e.preventDefault();
      e.stopPropagation();
      startHandle(this.view, this, handle, e);
    });
  }
  update(node) {
    if (node.type !== this.node.type) return false;
    if (node.attrs !== this.node.attrs && JSON.stringify(node.attrs) !== JSON.stringify(this.node.attrs)) return false;
    this.node = node;
    return true;
  }
  selectNode() {
    this.dom.classList.add("pm-img-sel");
  }
  deselectNode() {
    this.dom.classList.remove("pm-img-sel");
  }
  stopEvent(e) {
    return e.type.startsWith("mouse") && Boolean(e.target.closest?.(".pm-h"));
  }
  ignoreMutation() {
    return true;
  }
}

/* ---------- mouse: resize, rotate, move ---------- */

function drag(e, onMove, onUp) {
  const x0 = e.clientX;
  const y0 = e.clientY;
  const move = (ev) => onMove(ev.clientX - x0, ev.clientY - y0, ev);
  const up = (ev) => {
    window.removeEventListener("mousemove", move, true);
    window.removeEventListener("mouseup", up, true);
    onUp(ev.clientX - x0, ev.clientY - y0, ev);
  };
  window.addEventListener("mousemove", move, true);
  window.addEventListener("mouseup", up, true);
}

function commit(view, iv, patch) {
  const pos = iv.getPos();
  if (typeof pos !== "number") return;
  const node = view.state.doc.nodeAt(pos);
  if (!node || node.type.name !== "image") return;
  const tr = view.state.tr.setNodeMarkup(pos, null, { ...node.attrs, ...patch });
  tr.setSelection(NodeSelection.create(tr.doc, pos));
  view.dispatch(tr);
  view.focus();
}

function startHandle(view, iv, handle, e) {
  const a = iv.node.attrs;
  const box = iv.dom.querySelector(".pm-img-box");
  const sc = scaleOf(iv.dom);
  const { w: w0, h: h0 } = sizeOf(a);
  const which = handle.dataset.h;
  if (which === "rot") {
    const r = box.getBoundingClientRect();
    const cx = r.left + r.width / 2;
    const cy = r.top + r.height / 2;
    const angle = (ev) => {
      let deg = (Math.atan2(ev.clientY - cy, ev.clientX - cx) * 180) / Math.PI + 90;
      if (ev.shiftKey) deg = Math.round(deg / 15) * 15;
      return ((Math.round(deg) % 360) + 360) % 360;
    };
    const base = box.style.transform.replace(/rotate\([^)]*\)\s*/, "");
    drag(
      e,
      (_dx, _dy, ev) => {
        box.style.transform = `rotate(${angle(ev)}deg) ${base}`;
      },
      (_dx, _dy, ev) => {
        commit(view, iv, { rot: angle(ev) * 60000 });
        log.debug("picture rotated");
      },
    );
    return;
  }
  const corner = which.length === 2;
  const sizeFor = (dx, dy, ev) => {
    const ux = dx / sc;
    const uy = dy / sc;
    let w = w0 + (which.includes("e") ? ux : which.includes("w") ? -ux : 0);
    let h = h0 + (which.includes("s") ? uy : which.includes("n") ? -uy : 0);
    if (corner && !ev.shiftKey) {
      // Corners keep the proportions (the larger change decides)
      const k = Math.max(w / w0, h / h0);
      w = w0 * k;
      h = h0 * k;
    }
    return { w: Math.max(8, w), h: Math.max(8, h) };
  };
  drag(
    e,
    (dx, dy, ev) => {
      const { w, h } = sizeFor(dx, dy, ev);
      sizeBox(box, a, w, h);
      if ((a.wrap || "inline") === "inline") {
        iv.dom.style.width = `${w}px`;
        iv.dom.style.height = `${h}px`;
      }
    },
    (dx, dy, ev) => {
      if (Math.abs(dx) < 1 && Math.abs(dy) < 1) return;
      const { w, h } = sizeFor(dx, dy, ev);
      commit(view, iv, { cx: Math.round(w * EMU_PX), cy: Math.round(h * EMU_PX) });
      log.debug(`picture resized to ${Math.round(w)}×${Math.round(h)} px`);
    },
  );
}

/** New offsets for a floating picture moved by (dx, dy) pixels on the page. */
export function movedPosition(a, geo, dx, dy) {
  if (!geo) return {};
  const x = geo.x + dx;
  const y = geo.y + dy;
  const relH = a.posH?.rel === "character" || !a.posH ? "column" : a.posH.rel;
  const relV = a.posV?.rel ?? "paragraph";
  const bx = geo.bases.h[relH] ?? geo.bases.h.column;
  const by = geo.bases.v[relV] ?? geo.bases.v.paragraph;
  return {
    posH: { rel: relH, align: null, off: Math.round((x - bx) * EMU_PX) },
    posV: { rel: relV, align: null, off: Math.round((y - by) * EMU_PX) },
  };
}

function startMove(view, iv, e) {
  const box = iv.dom.querySelector(".pm-img-box");
  const sc = scaleOf(iv.dom);
  const left0 = parseFloat(box.style.left) || 0;
  const top0 = parseFloat(box.style.top) || 0;
  drag(
    e,
    (dx, dy) => {
      box.style.left = `${left0 + dx / sc}px`;
      box.style.top = `${top0 + dy / sc}px`;
      iv.dom.classList.add("pm-img-moving");
    },
    (dx, dy) => {
      iv.dom.classList.remove("pm-img-moving");
      if (Math.abs(dx) < 3 && Math.abs(dy) < 3) {
        box.style.left = `${left0}px`;
        box.style.top = `${top0}px`;
        return;
      }
      commit(view, iv, movedPosition(iv.node.attrs, iv.geo, dx / sc, dy / sc));
      log.debug("picture moved");
    },
  );
}

/* ---------- the plugin ---------- */

/** Pictures pasted from web pages (data: URLs) are stored in the core, then shown. */
const storing = new Set();
function storePending(view) {
  const found = [];
  view.state.doc.descendants((n, pos) => {
    if (n.type.name === "image" && n.attrs.pending && !storing.has(n.attrs.pending)) found.push({ src: n.attrs.pending, pos });
  });
  for (const { src } of found) {
    storing.add(src);
    (async () => {
      let attrs = null;
      try {
        const blob = await (await fetch(src)).blob();
        attrs = await preparePicture(blob, maxWidthAt(view.state));
      } catch (e) {
        log.warn(`pasted picture not stored: ${e}`);
      }
      storing.delete(src);
      const tr = view.state.tr;
      view.state.doc.descendants((n, pos) => {
        if (n.type.name !== "image" || n.attrs.pending !== src) return;
        if (attrs) tr.setNodeMarkup(pos, null, { ...n.attrs, ...attrs, pending: null, cx: n.attrs.cx || attrs.cx, cy: n.attrs.cy || attrs.cy, ox: attrs.cx, oy: attrs.cy });
        else tr.delete(pos, pos + n.nodeSize);
      });
      if (tr.docChanged) view.dispatch(tr.setMeta("addToHistory", false));
    })();
  }
}

/** A picture that wraps text and is placed from its paragraph (see files/docx_images.rs). */
const movableFloat = (n) => n.type.name === "image" && FLOATING.includes(n.attrs.wrap) && n.attrs.posV?.rel !== "line" && n.attrs.posH?.rel !== "character";

/**
 * Floating pictures go to the start of their paragraph, so the text wraps around them from
 * the paragraph's first line (their position does not depend on the anchor's place).
 */
function floatsFirst(state) {
  const moves = [];
  state.doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    let lead = 0;
    let leading = true;
    node.forEach((child, off) => {
      if (movableFloat(child)) {
        if (leading) lead += child.nodeSize;
        else moves.push({ from: pos + 1 + off, node: child, to: pos + 1 + lead });
      } else leading = false;
    });
    return false;
  });
  if (!moves.length) return null;
  const tr = state.tr;
  const sel = state.selection;
  let selectAt = null;
  // From the end, so earlier positions stay valid
  for (const m of moves.reverse()) {
    tr.delete(m.from, m.from + m.node.nodeSize);
    tr.insert(m.to, m.node);
    if (sel instanceof NodeSelection && sel.from === m.from) selectAt = m.to;
  }
  if (selectAt !== null) tr.setSelection(NodeSelection.create(tr.doc, selectAt));
  return tr;
}

/*
 * WebKit moves the DOM selection a moment after a picture (or a field) is selected (when the picture is
 * drawn again, or the text gets the focus back): the editor would read that as the caret
 * next to the picture. Such a change, not made with the mouse or the keyboard and right
 * after the selection, is ignored.
 */
let selectedAt = 0;
let lastInput = 0;
/** A selected object in the text (picture, field…): {node, pos} or null. */
function selectedAtom(state) {
  const sel = state?.selection;
  return sel instanceof NodeSelection && sel.node.isInline ? { node: sel.node, pos: sel.from } : null;
}

function strayChange(tr, state) {
  const s = selectedAtom(state);
  if (!s || tr.docChanged || !tr.selectionSet || tr.getMeta("pointer") || tr.getMeta(key)) return false;
  if (Date.now() - selectedAt > 700 || lastInput > selectedAt) return false;
  const n = tr.selection;
  return n.empty && Math.abs(n.from - s.pos) <= 2;
}

export function imagesPlugin() {
  return new Plugin({
    key,
    filterTransaction: (tr, state) => !strayChange(tr, state),
    appendTransaction: (trs, _old, state) => (trs.some((t) => t.docChanged) ? floatsFirst(state) : null),
    view(v) {
      storePending(v);
      return {
        update: (view, prev) => {
          const now = selectedAtom(view.state);
          if (now && (now.pos !== selectedAtom(prev)?.pos || view.state.doc !== prev.doc)) selectedAt = Date.now();
          if (view.state.doc !== prev.doc) storePending(view);
        },
      };
    },
    props: {
      nodeViews: { image: (node, view, getPos) => new ImageView(node, view, getPos) },
      handleDOMEvents: {
        keydown() {
          lastInput = Date.now();
          return false;
        },
        mousedown(view, e) {
          lastInput = Date.now();
          if (e.button !== 0) return false;
          const iv = viewOfNode(e.target);
          if (!iv || iv.view !== view || e.target.closest?.(".pm-h")) return false;
          // A floating picture is selected and moved at once; one in line is left to the
          // editor (selected, dragged into the text)
          if ((iv.node.attrs.wrap || "inline") !== "inline") {
            e.preventDefault();
            const pos = iv.getPos();
            if (typeof pos === "number") view.dispatch(view.state.tr.setSelection(NodeSelection.create(view.state.doc, pos)));
            view.focus();
            startMove(view, iv, e);
            return true;
          }
          return false;
        },
      },
      handleKeyDown(view, e) {
        // Arrows move a selected floating picture (Ctrl: by one pixel)
        const s = selectedImage(view.state);
        if (!s || (s.node.attrs.wrap || "inline") === "inline" || !/^Arrow/.test(e.key) || e.altKey) return false;
        const step = e.ctrlKey || e.metaKey ? 1 : 8;
        const dx = e.key === "ArrowLeft" ? -step : e.key === "ArrowRight" ? step : 0;
        const dy = e.key === "ArrowUp" ? -step : e.key === "ArrowDown" ? step : 0;
        const dom = view.nodeDOM(s.pos);
        if (!dom?.pmImage?.geo) return false;
        setImage(movedPosition(s.node.attrs, dom.pmImage.geo, dx, dy), view);
        return true;
      },
      handlePaste(view, e) {
        const cd = e.clipboardData;
        const files = [...(cd?.files ?? [])].filter((f) => /^image\//.test(f.type));
        const text = cd?.getData("text/plain") ?? "";
        const html = cd?.getData("text/html") ?? "";
        if (files.length && !text.trim() && !/<(p|div|span|table|h\d)\b/i.test(html)) {
          insertBlobs(view, files);
          log.info(`paste: ${files.length} picture(s)`);
          return true;
        }
        const remoteOnly = !files.length && !text.trim() && /<img\b/i.test(html) && !/src=["']?data:/i.test(html) && !/<(p|div|table|h\d)\b/i.test(html);
        if (remoteOnly || (!files.length && !text && !html && !(cd?.types?.length))) {
          // Nothing the page can read: maybe a picture on the system clipboard
          clipboardPicture().then((b) => {
            if (b) insertBlobs(view, [b]);
          });
          return true;
        }
        return false;
      },
    },
  });
}

/* ---------- layout of floating pictures ---------- */

/**
 * Places the floating pictures of `view` on the pages of the last layout (`pages` as in
 * layout.js, `pr` the pages' client rectangle, `scale` the zoom). Returns true when a float
 * changed its size or shape, which changes how the text flows (the layout runs again).
 */
export function layoutImages(view, { pages, pr, scale }) {
  let changed = false;
  const P = (x) => (x - pr.left) / scale;
  const Q = (y) => (y - pr.top) / scale;
  const real = pages.filter((p) => !p.blank);
  if (!real.length) return false;
  for (const el of view.dom.querySelectorAll(".pm-img")) {
    const wrap = el.dataset.wrap;
    const iv = el.pmImage;
    if (!iv || wrap === "inline" || iv.view !== view) continue;
    const a = iv.node.attrs;
    const box = el.querySelector(".pm-img-box");
    const r = el.getBoundingClientRect();
    const ax = P(r.left);
    const ay = Q(r.top);
    let p = real[0];
    for (const x of real) if (x.top <= ay + 1) p = x;
    const g = p.g;
    const { w, h } = sizeOf(a);
    const [dT, dB, dL, dR] = distPx(a);
    // The column: the table cell holding the picture, else the page's text width
    const td = a.kept?.layoutInCell === false ? null : el.closest("td");
    let col = { left: p.x + g.left, right: p.x + g.pw - g.right };
    if (td) {
      const tr = td.getBoundingClientRect();
      const cs = getComputedStyle(td);
      col = { left: P(tr.left) + (parseFloat(cs.paddingLeft) || 0), right: P(tr.right) - (parseFloat(cs.paddingRight) || 0) };
    }
    const para = el.closest("p");
    const paraTop = para ? Math.max(Q(para.getBoundingClientRect().top), p.top + p.topEff) : ay;
    const bases = {
      h: { page: p.x, margin: col.left, column: col.left, character: ax, leftMargin: p.x, insideMargin: p.x, rightMargin: p.x + g.pw - g.right, outsideMargin: p.x + g.pw - g.right },
      v: { page: p.top, margin: p.top + g.top, topMargin: p.top, insideMargin: p.top, bottomMargin: p.top + g.ph - g.bottom, outsideMargin: p.top + g.ph - g.bottom, paragraph: paraTop, line: ay },
    };
    const spans = {
      h: { page: g.pw, margin: col.right - col.left, column: col.right - col.left, character: 0, leftMargin: g.left, insideMargin: g.left, rightMargin: g.right, outsideMargin: g.right },
      v: { page: g.ph, margin: g.ph - g.top - g.bottom, topMargin: g.top, insideMargin: g.top, bottomMargin: g.bottom, outsideMargin: g.bottom, paragraph: 0, line: 0 },
    };
    const H = a.posH ?? { rel: "column", align: "left" };
    const V = a.posV ?? { rel: "paragraph", align: null, off: 0 };
    const place = (P0, kind, size) => {
      const base = bases[kind][P0.rel] ?? bases[kind][kind === "h" ? "column" : "paragraph"];
      const span = spans[kind][P0.rel] ?? 0;
      if (!P0.align) return base + (P0.off || 0) / EMU_PX;
      if (P0.align === "center") return base + (span - size) / 2;
      if (["right", "bottom", "outside"].includes(P0.align)) return base + span - size;
      return base;
    };
    let x = place(H, "h", w);
    let y = place(V, "v", h);
    // On its page (as Word lays out pictures that would go past the paper)
    y = Math.max(p.top, Math.min(y, p.top + g.ph - h));
    iv.geo = { x, y, w, h, page: pages.indexOf(p), bases };
    if (FLOATING.includes(wrap)) {
      const cs = el.style;
      const ml = parseFloat(cs.marginLeft) || 0;
      const mr = parseFloat(cs.marginRight) || 0;
      const top = Q(r.top);
      const full = wrap === "topBottom";
      // Text goes to one side: the one with more room (or the one asked for)
      const toRight = a.side === "right" || (a.side !== "left" && x + w / 2 <= (col.left + col.right) / 2);
      const right = !full && !toRight;
      let css;
      let boxLeft;
      let inset;
      const dy = y - top;
      const height = Math.max(1, dy + h + dB);
      const it = Math.max(0, dy - dT);
      if (!right) {
        const paraLeft = P(r.left) - ml;
        const left = col.left;
        const edge = full ? col.right : x + w + dR;
        const width = Math.max(1, edge - left);
        boxLeft = x - left;
        inset = `inset(${it.toFixed(1)}px 0px 0px ${full ? 0 : Math.max(0, x - dL - left).toFixed(1)}px)`;
        css = `float:left;margin-left:${(left - paraLeft).toFixed(1)}px;margin-right:0px;width:${width.toFixed(1)}px;height:${height.toFixed(1)}px`;
      } else {
        const paraRight = P(r.right) + mr;
        const rightEdge = col.right;
        const start = x - dL;
        const width = Math.max(1, rightEdge - start);
        boxLeft = x - start;
        inset = `inset(${it.toFixed(1)}px ${Math.max(0, rightEdge - (x + w + dR)).toFixed(1)}px 0px 0px)`;
        css = `float:right;margin-right:${(paraRight - rightEdge).toFixed(1)}px;margin-left:0px;width:${width.toFixed(1)}px;height:${height.toFixed(1)}px`;
      }
      css += `;shape-outside:${inset};-webkit-shape-outside:${inset}`;
      if (el.dataset.css !== css) {
        const prev = el.dataset.css ?? "";
        el.dataset.css = css;
        el.setAttribute("style", css);
        // Only a real difference changes the flow of the text (not rounding)
        if (Math.abs(numbersOf(prev) - numbersOf(css)) > 0.6 || !prev) changed = true;
      }
      box.style.left = `${boxLeft}px`;
      box.style.top = `${dy}px`;
    } else {
      box.style.left = `${x - ax}px`;
      box.style.top = `${y - ay}px`;
    }
  }
  return changed;
}

const numbersOf = (s) => (s.match(/-?\d+(\.\d+)?/g) ?? []).reduce((t, v) => t + Math.abs(Number(v)), 0);

/** Rectangles of the floating pictures: the page layout skips them when it looks for lines. */
export function floatRects(root) {
  const out = [];
  for (const el of root.querySelectorAll('.pm-img:not([data-wrap="inline"])')) {
    for (const x of [el, ...el.querySelectorAll("*")]) {
      const r = x.getBoundingClientRect();
      if (r.height > 0.5) out.push(r);
    }
  }
  return out;
}

/**
 * Pictures in a header or footer drawn on a sheet: floating ones are placed on the page
 * (they do not move the header's text). `box` is the header element on the sheet, `p` its
 * page; the sheet is at (0, 0) of `sheetRect`.
 */
export function placeStaticImages(box, p, sheetRect, scale) {
  const g = p.g;
  for (const el of box.querySelectorAll(".pm-img")) {
    const wrap = el.dataset.wrap;
    if (wrap === "inline") continue;
    let a = el.pmImage?.node.attrs;
    if (!a) {
      try {
        a = JSON.parse(el.dataset.img);
      } catch {
        continue;
      }
    }
    el.setAttribute("style", "display:inline-block;width:0;height:0;position:relative;vertical-align:top");
    el.dataset.wrap = wrap === "behind" ? "behind" : "front";
    const r = el.getBoundingClientRect();
    const ax = (r.left - sheetRect.left) / scale;
    const ay = (r.top - sheetRect.top) / scale;
    const para = el.closest("p");
    const paraTop = para ? (para.getBoundingClientRect().top - sheetRect.top) / scale : ay;
    const { w, h } = sizeOf(a);
    const H = a.posH ?? { rel: "column", align: "left" };
    const V = a.posV ?? { rel: "paragraph", off: 0 };
    const hb = { page: [0, g.pw], leftMargin: [0, g.left], insideMargin: [0, g.left], rightMargin: [g.pw - g.right, g.right], outsideMargin: [g.pw - g.right, g.right], character: [ax, 0] };
    const vb = { page: [0, g.ph], margin: [g.top, g.ph - g.top - g.bottom], topMargin: [0, g.top], insideMargin: [0, g.top], bottomMargin: [g.ph - g.bottom, g.bottom], outsideMargin: [g.ph - g.bottom, g.bottom], line: [ay, 0] };
    const [bx, sx] = hb[H.rel] ?? [g.left, g.pw - g.left - g.right];
    const [by, sy] = vb[V.rel] ?? [paraTop, 0];
    const at = (P0, b, span, size) => (!P0.align ? b + (P0.off || 0) / EMU_PX : P0.align === "center" ? b + (span - size) / 2 : ["right", "bottom", "outside"].includes(P0.align) ? b + span - size : b);
    const box2 = el.querySelector(".pm-img-box");
    box2.style.left = `${at(H, bx, sx, w) - ax}px`;
    box2.style.top = `${at(V, by, sy, h) - ay}px`;
  }
}

/** Kind of a picture part that cannot be shown (for messages). */
export const kindOf = (name) => extOf(name).toUpperCase();
