// Anacleth Scribe: how a picture looks in the text (stage 7g). Used by the schema (copy and
// paste, headers and footers drawn on the sheets) and by the picture node view (images.js).
//
// A picture is a span `.pm-img` (its place in the text) holding a box `.pm-img-box` (size,
// rotation, flips; overflow hidden for the crop) with the <img>. In line with the text the
// span has the picture's size; a picture with text wrapping is a float whose size and shape
// (CSS shape-outside) images.js sets from the page layout; behind or in front of the text the
// span is a point and the box is placed on the page around it.
import { t } from "../i18n.js";
import { logger } from "../log.js";

const log = logger("scribe-images");

/** EMU per CSS pixel (96 per inch). */
export const EMU_PX = 9525;

/* ---------- picture parts: bytes from the core, shown through blob URLs ---------- */

const urls = new Map(); // part name → {url, promise}
const MIME = { png: "image/png", jpeg: "image/jpeg", jpg: "image/jpeg", jpe: "image/jpeg", gif: "image/gif", bmp: "image/bmp", svg: "image/svg+xml", webp: "image/webp" };
/** Extensions WebKit can show. */
export const SHOWN = Object.keys(MIME);

export const extOf = (name) => String(name ?? "").split(".").pop().toLowerCase();

/** The URL of a picture part already loaded (null until then). */
export function mediaUrl(name) {
  return urls.get(name)?.url ?? null;
}

/** Loads a picture part; every <img data-media> showing it gets its source. */
export function loadMedia(name) {
  if (!name || !SHOWN.includes(extOf(name))) return Promise.resolve(null);
  let e = urls.get(name);
  if (e) return e.promise;
  e = { url: null, promise: null };
  urls.set(name, e);
  e.promise = (async () => {
    try {
      const bytes = await window.__TAURI__.core.invoke("scribe_media", { name });
      const blob = new Blob([bytes], { type: MIME[extOf(name)] ?? "application/octet-stream" });
      e.url = URL.createObjectURL(blob);
      for (const img of document.querySelectorAll("img[data-media]")) if (img.dataset.media === name && img.getAttribute("src") !== e.url) img.src = e.url;
      return e.url;
    } catch (err) {
      log.warn(`picture ${name} not loaded: ${err}`);
      urls.delete(name);
      return null;
    }
  })();
  return e.promise;
}

/** A picture added in this window: its URL is known at once (no round trip). */
export function rememberMedia(name, blob) {
  const url = URL.createObjectURL(blob);
  urls.set(name, { url, promise: Promise.resolve(url) });
  return url;
}

/* ---------- the picture's elements ---------- */

export const FLOATING = ["square", "tight", "through", "topBottom"];
export const ON_LAYER = ["behind", "front"];

/** Size in CSS pixels. */
export function sizeOf(a) {
  return { w: Math.max(1, (a.cx || EMU_PX) / EMU_PX), h: Math.max(1, (a.cy || EMU_PX) / EMU_PX) };
}

function transformOf(a) {
  const parts = [];
  if (a.rot) parts.push(`rotate(${a.rot / 60000}deg)`);
  if (a.flipH || a.flipV) parts.push(`scale(${a.flipH ? -1 : 1},${a.flipV ? -1 : 1})`);
  return parts.join(" ");
}

/** The rectangle a picture turned by its rotation covers. */
export function rotatedBox(a, w, h) {
  const rad = (((a.rot || 0) / 60000) * Math.PI) / 180;
  const c = Math.abs(Math.cos(rad));
  const sn = Math.abs(Math.sin(rad));
  if (sn < 1e-6) return { bw: w, bh: h };
  return { bw: w * c + h * sn, bh: w * sn + h * c };
}

/** Lays out the box and the picture inside it (crop) for a size. */
export function sizeBox(box, a, w, h) {
  box.style.width = `${w}px`;
  box.style.height = `${h}px`;
  const img = box.querySelector("img");
  if (!img) return;
  const c = (a.crop ?? [0, 0, 0, 0]).map((v) => (v || 0) / 100000);
  const fw = w / Math.max(0.01, 1 - c[0] - c[2]);
  const fh = h / Math.max(0.01, 1 - c[1] - c[3]);
  Object.assign(img.style, { width: `${fw}px`, height: `${fh}px`, left: `${-c[0] * fw}px`, top: `${-c[1] * fh}px` });
}

/**
 * The elements of a picture. `live` (the editor's node view) adds the handles; otherwise the
 * attributes travel with the element (copy and paste).
 */
export function buildImage(a, live = false) {
  const wrap = a.wrap || "inline";
  const { w, h } = sizeOf(a);
  const outer = document.createElement("span");
  outer.className = "pm-img";
  outer.dataset.wrap = wrap;
  outer.contentEditable = "false";
  if (!live) outer.dataset.img = JSON.stringify(a);
  const box = document.createElement("span");
  box.className = "pm-img-box";
  const tf = transformOf(a);
  if (tf) box.style.transform = tf;
  const name = a.svg || a.media;
  if (name && SHOWN.includes(extOf(name))) {
    const img = document.createElement("img");
    img.dataset.media = name;
    img.draggable = false;
    img.alt = a.decorative ? "" : a.descr || "";
    const url = mediaUrl(name);
    if (url) img.src = url;
    else loadMedia(name);
    // (the crop clips the picture, not the handles)
    const clip = document.createElement("span");
    clip.className = "pm-img-clip";
    clip.append(img);
    box.append(clip);
  } else {
    box.classList.add("pm-img-missing");
    box.dataset.label = a.pending ? t("scribe.img.loading") : `${t("scribe.img.picture")} ${name ? `(${extOf(name).toUpperCase()})` : ""}`;
  }
  sizeBox(box, a, w, h);
  if (wrap === "inline") {
    // A rotated picture takes the room of its turned rectangle (Word's effect extent)
    const { bw, bh } = rotatedBox(a, w, h);
    outer.style.width = `${bw}px`;
    outer.style.height = `${bh}px`;
    if (bw !== w || bh !== h) Object.assign(box.style, { left: `${(bw - w) / 2}px`, top: `${(bh - h) / 2}px` });
  } else if (FLOATING.includes(wrap)) {
    // Until the page layout places it: a float of its own size at the start of the line
    const d = (a.dist ?? [0, 0, 0, 0]).map((v) => (v || 0) / EMU_PX);
    outer.style.cssText = `float:left;width:${w + d[3]}px;height:${h + d[1]}px`;
    Object.assign(box.style, { left: "0px", top: "0px" });
  } else {
    Object.assign(box.style, { left: "0px", top: "0px" });
  }
  if (a.descr && !a.decorative) outer.title = a.descr;
  if (live) {
    for (const k of ["nw", "n", "ne", "e", "se", "s", "sw", "w", "rot"]) {
      const hd = document.createElement("span");
      hd.className = `pm-h pm-h-${k}`;
      hd.dataset.h = k;
      box.append(hd);
    }
  }
  outer.append(box);
  return outer;
}

/** Attributes of a picture element made by buildImage (copy and paste). */
export function attrsOfElement(dom) {
  try {
    return JSON.parse(dom.dataset.img);
  } catch {
    return false;
  }
}
