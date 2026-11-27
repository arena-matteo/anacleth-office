// Anacleth Scribe: the pictures' interface (stage 7g). Insert › Pictures (PAG-IMG-001), the
// contextual tab Picture Format (reset, alt text, position, text wrapping, rotate, size:
// PAG-IMG-003/005/011), the Layout dialog (position, text wrapping, size: PAG-IMG-004), the
// Alt Text dialog, the right-click menu entries and files dropped on the window.
import { TextSelection } from "../../vendor/prosemirror-state/index.js";
import { t } from "../i18n.js";
import { logger } from "../log.js";
import { el, sheetDialog } from "../sheetdlg.js";
import { contextTab } from "../context.js";
import { getView, onChange } from "./doc.js";
import { cm, parseLength } from "./dialogs.js";
import { EMU_PX, FLOATING, sizeOf } from "./imgdom.js";
import { flip, geometryOf, keepSelected, insertFiles, movedPosition, resetImage, rotateBy, selectedImage, setImage, setImageNotice, setMaxWidth, setPreset, setWrap } from "./images.js";
import { cmd, group, menu, sectWidth, stack } from "./tableui.js";
import { textWidthAt } from "./tables.js";

const log = logger("scribe-images");

const ICONS = {
  picture: '<rect x="3" y="5" width="18" height="14" rx="1.5"/><circle cx="8.5" cy="10" r="1.8"/><path d="m3 17 5-5 4 4 3-3 6 6"/>',
  reset: '<path d="M4 12a8 8 0 1 0 2.4-5.7"/><path d="M4 4v4h4"/>',
  alt: '<rect x="3" y="5" width="18" height="14" rx="1.5"/><path d="M7 15l2.5-6 2.5 6M8 13h3M14 9v6h3"/>',
  position: '<rect x="3" y="3" width="18" height="18" rx="1"/><rect x="12" y="6" width="6" height="5" fill="currentColor" opacity=".35"/><path d="M6 7h4M6 10h4M6 13h12M6 16h12"/>',
  wrap: '<rect x="8" y="8" width="8" height="8" fill="currentColor" opacity=".35"/><path d="M3 5h18M3 8h3M3 11h3M3 14h3M18 8h3M18 11h3M18 14h3M3 19h18"/>',
  rotate: '<path d="M20 12a8 8 0 1 1-2.4-5.7"/><path d="M20 4v4h-4"/><rect x="9" y="9" width="6" height="6"/>',
  layout: '<rect x="3" y="4" width="18" height="16" rx="1.5"/><rect x="6" y="7" width="6" height="5"/><path d="M14 8h4M14 11h4M6 15h12"/>',
};

const emuToTw = (emu) => emu / 635;
/** After a dialog: focus goes back to the text first (WebKit then moves the selection). */
const settle = () => new Promise((r) => setTimeout(r, 40));
const twToEmu = (tw) => Math.round(tw * 635);
const view = () => getView();
const sel = () => selectedImage(view()?.state);

/* ---------- Insert › Pictures ---------- */

/** Width a new picture may take at the cursor, in pixels (the column or the table cell). */
function maxWidth(state) {
  return Math.max(40, textWidthAt(state, sectWidth()) / 15);
}

async function pickAndInsert() {
  const paths = await window.__TAURI__.core.invoke("scribe_pick_images").catch(() => []);
  if (!paths?.length) return view().focus();
  log.info(`insert ${paths.length} picture(s)`);
  await insertFiles(paths);
}

export function insertPicturesGroup() {
  return group(t("scribe.img.group.illustrations"), cmd(ICONS.picture, t("scribe.img.pictures"), () => pickAndInsert(), t("scribe.img.pictures.tip")));
}

/* ---------- menus ---------- */

export const WRAPS = ["inline", "square", "tight", "through", "topBottom", "behind", "front"];

function wrapItems(cur) {
  return [...WRAPS.map((w) => [t(`scribe.img.wrap.${w}`), () => setWrap(w), w === cur]), null, [`${t("scribe.img.moreLayout")}…`, () => openLayout("wrap")]];
}

const PRESETS = [
  ["top", "left"], ["top", "center"], ["top", "right"],
  ["center", "left"], ["center", "center"], ["center", "right"],
  ["bottom", "left"], ["bottom", "center"], ["bottom", "right"],
];

function positionItems(a) {
  const items = [[t("scribe.img.wrap.inline"), () => setWrap("inline"), (a.wrap || "inline") === "inline"], t("scribe.img.withWrap")];
  for (const [v, h] of PRESETS) {
    const on = a.posH?.rel === "margin" && a.posH?.align === h && a.posV?.rel === "margin" && a.posV?.align === v && FLOATING.includes(a.wrap);
    items.push([t(`scribe.img.pos.${v}.${h}`), () => setPreset(h, v), on]);
  }
  items.push(null, [`${t("scribe.img.moreLayout")}…`, () => openLayout("position")]);
  return items;
}

function rotateItems() {
  return [
    [t("scribe.img.rot.right"), () => rotateBy(90)],
    [t("scribe.img.rot.left"), () => rotateBy(-90)],
    [t("scribe.img.flip.v"), () => flip("v")],
    [t("scribe.img.flip.h"), () => flip("h")],
    null,
    [`${t("scribe.img.rot.more")}…`, () => openLayout("size")],
  ];
}

/* ---------- the contextual tab ---------- */

function field(label, value, apply) {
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
}

/** Size from the ribbon or the dialog: proportional (as pictures are), at least 1 mm. */
function resizeTo(which, tw) {
  if (!tw || tw <= 0) return;
  setImage((a) => {
    const k = which === "h" ? twToEmu(tw) / a.cy : twToEmu(tw) / a.cx;
    return { cx: Math.max(36000, Math.round(a.cx * k)), cy: Math.max(36000, Math.round(a.cy * k)) };
  });
}

function formatGroups() {
  const s = sel();
  if (!s) return [];
  const a = s.node.attrs;
  const wrap = a.wrap || "inline";
  return [
    group(t("scribe.img.group.adjust"), cmd(ICONS.reset, t("scribe.img.reset"), () => resetImage(), t("scribe.img.reset.tip"))),
    group(t("scribe.img.group.access"), cmd(ICONS.alt, t("scribe.img.alt"), () => openAltText())),
    group(
      t("scribe.img.group.arrange"),
      cmd(ICONS.position, t("scribe.img.position"), (anchor) => menu(anchor, positionItems(a))),
      cmd(ICONS.wrap, t("scribe.img.wrapText"), (anchor) => menu(anchor, wrapItems(wrap))),
      cmd(ICONS.rotate, t("scribe.img.rotate"), (anchor) => menu(anchor, rotateItems())),
    ),
    group(
      t("scribe.img.group.size"),
      stack(
        field(t("scribe.img.height"), cm(emuToTw(a.cy)), (v) => resizeTo("h", parseLength(v))),
        field(t("scribe.img.width"), cm(emuToTw(a.cx)), (v) => resizeTo("w", parseLength(v))),
      ),
      cmd(ICONS.layout, t("scribe.img.layout"), () => openLayout("size"), t("scribe.img.layout.tip")),
    ),
  ];
}

let shown = false;
let sig = "";
function update(st) {
  const s = selectedImage(st);
  if (!s) {
    if (shown) contextTab.clear("image");
    shown = false;
    sig = "";
    return;
  }
  const a = s.node.attrs;
  const next = `${s.pos}|${a.cx}|${a.cy}|${a.wrap}|${JSON.stringify(a.posH)}|${JSON.stringify(a.posV)}`;
  if (!shown) {
    contextTab.set("image", [{ label: t("scribe.img.tab"), build: formatGroups }], true);
    shown = true;
    sig = next;
    return;
  }
  if (next !== sig) {
    sig = next;
    contextTab.refresh("image");
  }
}

/* ---------- dialogs ---------- */

/** Alt Text (PAG-IMG-011): a description, or marked as decorative. */
export async function openAltText() {
  const s = sel();
  if (!s) return;
  const a = s.node.attrs;
  const text = el("textarea", { rows: 5, value: a.descr || "" });
  text.value = a.descr || "";
  const deco = el("input", { type: "checkbox", checked: Boolean(a.decorative) });
  const sync = () => {
    text.disabled = deco.checked;
  };
  deco.addEventListener("change", sync);
  sync();
  const body = el(
    "div",
    { className: "img-alt" },
    el("p", { className: "pg-sub", textContent: t("scribe.img.alt.help") }),
    text,
    el("label", { className: "check" }, deco, el("span", { textContent: t("scribe.img.alt.decorative") })),
  );
  const r = await sheetDialog({ title: t("scribe.img.alt"), body, cls: "img-alt-dlg", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }], onOpen: () => text.focus() });
  await settle();
  if (r !== "ok") return setImage({}, view(), s.pos) && keepSelected(s.pos);
  setImage({ descr: text.value.trim(), decorative: deco.checked }, view(), s.pos);
  keepSelected(s.pos);
  log.debug("alt text set");
}

const H_RELS = ["margin", "page", "column", "character", "leftMargin", "rightMargin", "insideMargin", "outsideMargin"];
const V_RELS_ALIGN = ["margin", "page", "line", "topMargin", "bottomMargin", "insideMargin", "outsideMargin"];
const V_RELS_ABS = ["paragraph", "margin", "page", "line", "topMargin", "bottomMargin", "insideMargin", "outsideMargin"];

function select(values, cur, label) {
  const x = el("select");
  for (const v of values) x.add(new Option(label(v), v));
  x.value = values.includes(cur) ? cur : values[0];
  return x;
}

/** Layout (PAG-IMG-004): position, text wrapping and size, on three tabs. */
export async function openLayout(tab = "position") {
  const s = sel();
  if (!s) return;
  const a = s.node.attrs;
  const v = view();
  const geo = geometryOf(s.pos, v);
  const inline = (a.wrap || "inline") === "inline";
  const row = (label, ...ctrls) => el("div", { className: "fc-row" }, el("span", { textContent: label }), ...ctrls);
  const radio = (name, checked, label) => {
    const r = el("input", { type: "radio", name, checked });
    return { r, label: el("label", { className: "check" }, r, el("span", { textContent: label })) };
  };

  // Position
  const H = a.posH ?? { rel: "column", align: "left", off: null };
  const V = a.posV ?? { rel: "paragraph", align: null, off: 0 };
  const hAlignOn = radio("img-h", Boolean(H.align), t("scribe.img.lay.alignment"));
  const hAbsOn = radio("img-h", !H.align, t("scribe.img.lay.absolute"));
  const hAlign = select(["left", "center", "right"], H.align ?? "left", (x) => t(`scribe.img.lay.h.${x}`));
  const hAlignRel = select(H_RELS, H.rel, (x) => t(`scribe.img.rel.${x}`));
  const hOff = el("input", { type: "text", value: cm(emuToTw(H.off || 0)) });
  const hAbsRel = select(H_RELS, H.rel, (x) => t(`scribe.img.rel.${x}`));
  const vAlignOn = radio("img-v", Boolean(V.align), t("scribe.img.lay.alignment"));
  const vAbsOn = radio("img-v", !V.align, t("scribe.img.lay.absolute"));
  const vAlign = select(["top", "center", "bottom"], V.align ?? "top", (x) => t(`scribe.img.lay.v.${x}`));
  const vAlignRel = select(V_RELS_ALIGN, V.rel, (x) => t(`scribe.img.rel.${x}`));
  const vOff = el("input", { type: "text", value: cm(emuToTw(V.off || 0)) });
  const vAbsRel = select(V_RELS_ABS, V.rel, (x) => t(`scribe.img.rel.${x}`));
  const moveWith = el("input", { type: "checkbox", checked: ["paragraph", "line"].includes(V.rel) });
  const overlap = el("input", { type: "checkbox", checked: a.kept?.allowOverlap !== false });
  const inCell = el("input", { type: "checkbox", checked: a.kept?.layoutInCell !== false });
  const posPane = inline
    ? el("div", {}, el("p", { className: "pg-sub", textContent: t("scribe.img.lay.inlineNote") }))
    : el(
        "div",
        {},
        el("fieldset", {}, el("legend", { textContent: t("scribe.img.lay.horizontal") }), row("", hAlignOn.label, hAlign, el("span", { textContent: t("scribe.img.lay.relTo") }), hAlignRel), row("", hAbsOn.label, hOff, el("span", { textContent: t("scribe.img.lay.rightOf") }), hAbsRel)),
        el("fieldset", {}, el("legend", { textContent: t("scribe.img.lay.vertical") }), row("", vAlignOn.label, vAlign, el("span", { textContent: t("scribe.img.lay.relTo") }), vAlignRel), row("", vAbsOn.label, vOff, el("span", { textContent: t("scribe.img.lay.below") }), vAbsRel)),
        el(
          "fieldset",
          {},
          el("legend", { textContent: t("scribe.img.lay.options") }),
          el("label", { className: "check" }, moveWith, el("span", { textContent: t("scribe.img.lay.moveWith") })),
          el("label", { className: "check" }, overlap, el("span", { textContent: t("scribe.img.lay.overlap") })),
          el("label", { className: "check" }, inCell, el("span", { textContent: t("scribe.img.lay.inCell") })),
        ),
      );

  // Text wrapping
  const wrapBox = el("div", { className: "img-wraps" });
  const wrapRadios = WRAPS.map((w) => {
    const r = el("input", { type: "radio", name: "img-wrap", value: w, checked: w === (a.wrap || "inline") });
    wrapBox.append(el("label", { className: "img-wrap-tile" }, r, el("span", { textContent: t(`scribe.img.wrap.${w}`) })));
    return r;
  });
  const sideBox = el("div", { className: "img-wraps" });
  const sideRadios = ["bothSides", "left", "right", "largest"].map((x) => {
    const r = el("input", { type: "radio", name: "img-side", value: x, checked: x === (a.side || "bothSides") });
    sideBox.append(el("label", { className: "img-wrap-tile" }, r, el("span", { textContent: t(`scribe.img.side.${x}`) })));
    return r;
  });
  const dist = (a.dist ?? [0, 0, 114300, 114300]).map((x) => el("input", { type: "text", value: cm(emuToTw(x || 0)) }));
  const wrapPane = el(
    "div",
    {},
    el("fieldset", {}, el("legend", { textContent: t("scribe.img.lay.style") }), wrapBox),
    el("fieldset", {}, el("legend", { textContent: t("scribe.img.lay.sides") }), sideBox),
    el("fieldset", {}, el("legend", { textContent: t("scribe.img.lay.distance") }), row(t("scribe.img.lay.top"), dist[0], el("span", { textContent: t("scribe.img.lay.left") }), dist[2]), row(t("scribe.img.lay.bottom"), dist[1], el("span", { textContent: t("scribe.img.lay.right") }), dist[3])),
  );

  // Size
  const ox = a.ox || a.cx;
  const oy = a.oy || a.cy;
  const hIn = el("input", { type: "text", value: cm(emuToTw(a.cy)) });
  const wIn = el("input", { type: "text", value: cm(emuToTw(a.cx)) });
  const rotIn = el("input", { type: "text", value: `${Math.round((a.rot || 0) / 60000)}°` });
  const hPct = el("input", { type: "text", value: `${Math.round((a.cy / oy) * 100)} %` });
  const wPct = el("input", { type: "text", value: `${Math.round((a.cx / ox) * 100)} %` });
  const lock = el("input", { type: "checkbox", checked: true });
  const pct = (x) => Number(String(x).replace(",", ".").replace("%", "").trim());
  const link = (src) => {
    const h = parseLength(hIn.value);
    const w = parseLength(wIn.value);
    if (src === "h" && h > 0) {
      hPct.value = `${Math.round((twToEmu(h) / oy) * 100)} %`;
      if (lock.checked) {
        wIn.value = cm(emuToTw((a.cx * twToEmu(h)) / a.cy));
        wPct.value = `${Math.round(((a.cx * twToEmu(h)) / a.cy / ox) * 100)} %`;
      }
    } else if (src === "w" && w > 0) {
      wPct.value = `${Math.round((twToEmu(w) / ox) * 100)} %`;
      if (lock.checked) {
        hIn.value = cm(emuToTw((a.cy * twToEmu(w)) / a.cx));
        hPct.value = `${Math.round(((a.cy * twToEmu(w)) / a.cx / oy) * 100)} %`;
      }
    } else if (src === "hp" && pct(hPct.value) > 0) {
      hIn.value = cm(emuToTw((oy * pct(hPct.value)) / 100));
      if (lock.checked) {
        wPct.value = hPct.value;
        wIn.value = cm(emuToTw((ox * pct(hPct.value)) / 100));
      }
    } else if (src === "wp" && pct(wPct.value) > 0) {
      wIn.value = cm(emuToTw((ox * pct(wPct.value)) / 100));
      if (lock.checked) {
        hPct.value = wPct.value;
        hIn.value = cm(emuToTw((oy * pct(wPct.value)) / 100));
      }
    }
  };
  hIn.addEventListener("change", () => link("h"));
  wIn.addEventListener("change", () => link("w"));
  hPct.addEventListener("change", () => link("hp"));
  wPct.addEventListener("change", () => link("wp"));
  const resetSize = el("button", { type: "button", textContent: t("scribe.img.lay.resetSize") });
  resetSize.addEventListener("click", () => {
    hIn.value = cm(emuToTw(oy));
    wIn.value = cm(emuToTw(ox));
    hPct.value = "100 %";
    wPct.value = "100 %";
  });
  const sizePane = el(
    "div",
    {},
    el("fieldset", {}, el("legend", { textContent: t("scribe.img.lay.size") }), row(t("scribe.img.height"), hIn), row(t("scribe.img.width"), wIn)),
    el("fieldset", {}, el("legend", { textContent: t("scribe.img.lay.rotation") }), row(t("scribe.img.lay.rotation"), rotIn)),
    el("fieldset", {}, el("legend", { textContent: t("scribe.img.lay.scale") }), row(t("scribe.img.height"), hPct, el("span", { textContent: t("scribe.img.width") }), wPct), el("label", { className: "check" }, lock, el("span", { textContent: t("scribe.img.lay.lock") }))),
    el("fieldset", {}, el("legend", { textContent: t("scribe.img.lay.original") }), row(`${t("scribe.img.height")}: ${cm(emuToTw(oy))} · ${t("scribe.img.width")}: ${cm(emuToTw(ox))}`, resetSize)),
  );

  const panes = { position: posPane, wrap: wrapPane, size: sizePane };
  const bar = el("div", { className: "fc-tabs", role: "tablist" });
  const host = el("div", { className: "fc-body" });
  const show = (name) => {
    host.replaceChildren(panes[name]);
    bar.querySelectorAll(".fc-tab").forEach((b) => b.setAttribute("aria-selected", String(b.dataset.tab === name)));
  };
  for (const name of Object.keys(panes)) {
    const b = el("button", { type: "button", className: "fc-tab", textContent: t(`scribe.img.lay.tab.${name}`) });
    b.dataset.tab = name;
    b.addEventListener("click", () => show(name));
    bar.append(b);
  }
  show(tab);
  const body = el("div", { className: "tbl-dialog img-layout" }, bar, host);
  const r = await sheetDialog({ title: t("scribe.img.layout"), body, cls: "tbl-props", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  await settle();
  if (r !== "ok") return setImage({}, v, s.pos) && keepSelected(s.pos);

  const patch = {};
  const newWrap = wrapRadios.find((x) => x.checked)?.value ?? a.wrap;
  patch.side = sideRadios.find((x) => x.checked)?.value ?? "bothSides";
  const d = dist.map((x, i) => {
    const tw = parseLength(x.value);
    return tw === null ? (a.dist?.[i] ?? 0) : Math.max(0, twToEmu(tw));
  });
  patch.dist = d;
  const h = parseLength(hIn.value);
  const w = parseLength(wIn.value);
  if (h > 0) patch.cy = twToEmu(h);
  if (w > 0) patch.cx = twToEmu(w);
  const deg = Number(String(rotIn.value).replace(",", ".").replace("°", "").trim());
  if (Number.isFinite(deg)) patch.rot = Math.round((((deg % 360) + 360) % 360) * 60000);
  if (!inline) {
    patch.posH = hAlignOn.r.checked ? { rel: hAlignRel.value, align: hAlign.value, off: null } : { rel: hAbsRel.value, align: null, off: twToEmu(parseLength(hOff.value) ?? 0) };
    patch.posV = vAlignOn.r.checked ? { rel: vAlignRel.value, align: vAlign.value, off: null } : { rel: vAbsRel.value, align: null, off: twToEmu(parseLength(vOff.value) ?? 0) };
    // "Move object with text": the vertical position follows the paragraph (or the page),
    // keeping the picture where it is
    const follows = ["paragraph", "line"].includes(patch.posV.rel);
    if (moveWith.checked !== follows && geo) {
      const rel = moveWith.checked ? "paragraph" : "page";
      patch.posV = { rel, align: null, off: Math.round((geo.y - geo.bases.v[rel]) * EMU_PX) };
    }
    patch.kept = { ...(a.kept ?? {}), allowOverlap: overlap.checked, layoutInCell: inCell.checked };
  }
  setImage(patch, v, s.pos);
  if (newWrap !== (a.wrap || "inline")) setWrap(newWrap, v, s.pos);
  keepSelected(s.pos);
  log.debug("picture layout set");
}

/* ---------- right-click menu ---------- */

/** Items for the right-click menu when a picture is selected. */
export function imageMenuItems() {
  const s = sel();
  if (!s) return [];
  return [
    t("scribe.img.wrapText"),
    ...WRAPS.map((w) => [t(`scribe.img.wrap.${w}`), () => setWrap(w), w === (s.node.attrs.wrap || "inline")]),
    null,
    [`${t("scribe.img.layout")}…`, () => openLayout("size")],
    [`${t("scribe.img.alt")}…`, () => openAltText()],
    [t("scribe.img.reset"), () => resetImage()],
  ];
}

/* ---------- start ---------- */

export function initImageUi(setStatus) {
  setMaxWidth(maxWidth);
  setImageNotice((msg, path) => {
    const m = /UNSUPPORTED_IMAGE:(\w+)/.exec(msg);
    setStatus(m ? t("scribe.img.unsupported", { kind: m[1] === "unknown" ? "?" : m[1].toUpperCase(), name: path ? path.split(/[\\/]/).pop() : "" }) : t("scribe.img.failed"));
  });
  let timer = 0;
  onChange((st) => {
    clearTimeout(timer);
    timer = setTimeout(() => update(getView()?.state ?? st), 60);
  });
  // Files dropped on the window: pictures go where they are dropped (PAG-IMG-001)
  const win = window.__TAURI__?.webviewWindow?.getCurrentWebviewWindow?.();
  win?.onDragDropEvent?.((ev) => {
    const p = ev.payload;
    if (p?.type !== "drop" || !p.paths?.length) return;
    const pics = p.paths.filter((x) => /\.(png|jpe?g|jpe|gif|bmp|svg|webp)$/i.test(x));
    if (!pics.length) return;
    const v = view();
    const dpr = window.devicePixelRatio || 1;
    const hit = v.posAtCoords({ left: p.position.x / dpr, top: p.position.y / dpr });
    if (hit) {
      const $p = v.state.doc.resolve(hit.pos);
      if ($p.parent.inlineContent) v.dispatch(v.state.tr.setSelection(TextSelection.near($p)));
    }
    log.info(`dropped ${pics.length} picture file(s)`);
    insertFiles(pics);
  })?.catch?.((e) => log.warn(`file drop not available: ${e}`));
}

export { movedPosition, sizeOf };
