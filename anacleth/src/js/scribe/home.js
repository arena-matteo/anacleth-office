// Anacleth Scribe, Home tab: Clipboard, Font and Paragraph groups (PAG-UI-002, PAG-TXT-007..010,
// PAG-PAR-001/002, PAG-TXT-003), Undo/Redo in the title band. The buttons follow the selection.
import { t } from "../i18n.js";
import { closePop, FONT_NAMES, fontStack, palette, popover } from "../ui.js";
import {
  align, baseFormat, canRedo, canUndo, clearFormatting, clipboard, continueNumbering, focus, formatAt, getState, indent, lastList, lineSpacing, listAt,
  marksShown, onChange, onPainter, painterActive, paragraphFormat, restartNumbering, runUndo, setMark, SIZES, startPainter, stepSize, stopPainter, toggle,
  toggleList, toggleMarks, toggleScript, toggleSpace, toggleUnderline,
} from "./doc.js";
import { openFontDialog, openParagraphDialog } from "./dialogs.js";
import { BULLETS, MULTILEVEL, NUMBERS, formatNumber } from "./lists.js";
import { HIGHLIGHTS, UNDERLINES } from "./schema.js";
import { openAdjustIndents, openSetValue } from "./stylesui.js";

const ICONS = {
  paste: '<path d="M8 4h8v3H8z"/><path d="M8 5.5H5.5v15h13v-15H16"/><path d="M9 12h6M9 15.5h6"/>',
  cut: '<circle cx="7" cy="17" r="3"/><circle cx="17" cy="17" r="3"/><path d="M9 15 18 3M15 15 6 3"/>',
  copy: '<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V5a1 1 0 0 0-1-1H5a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h3"/>',
  undo: '<path d="M9 14 4 9l5-5"/><path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11"/>',
  redo: '<path d="m15 14 5-5-5-5"/><path d="M20 9H9.5a5.5 5.5 0 0 0 0 11H13"/>',
  arrow: '<path d="m7 10 5 5 5-5"/>',
  painter: '<rect x="4" y="3" width="14" height="6" rx="1.5"/><path d="M18 6h2v5h-8v3"/><rect x="10.5" y="14" width="3" height="7" rx="1"/>',
  spacing: '<path d="M11 6h9M11 12h9M11 18h9M5 4v16M3 7l2-3 2 3M3 17l2 3 2-3"/>',
  launch: '<path d="M3 3h6M3 3v6M3 3l7 7M13 13H8M13 13V8"/>',
  grow: '<path d="M4 18 9 6l5 12M6 14h6M17 9V3M14 6h6"/>',
  shrink: '<path d="M4 18 9 6l5 12M6 14h6M14 5h6"/>',
  clear: '<path d="M5 18 10 6l5 12M7 14h6"/><path d="m15 13 6 6M21 13l-6 6"/>',
  color: '<path d="M7 17 12 5l5 12M9 13h6"/>',
  highlight: '<path d="m14 4 6 6-8 8H6v-6z"/><path d="m10 8 6 6"/>',
  left: '<path d="M4 6h16M4 10h10M4 14h16M4 18h10"/>',
  center: '<path d="M4 6h16M7 10h10M4 14h16M7 18h10"/>',
  right: '<path d="M4 6h16M10 10h10M4 14h16M10 18h10"/>',
  justify: '<path d="M4 6h16M4 10h16M4 14h16M4 18h16"/>',
  outdent: '<path d="M10 6h10M10 10h10M10 14h10M4 18h16M7 9l-3 3 3 3"/>',
  indent: '<path d="M10 6h10M10 10h10M10 14h10M4 18h16M4 9l3 3-3 3"/>',
  bullets: '<circle cx="5" cy="7" r="1.3"/><circle cx="5" cy="12" r="1.3"/><circle cx="5" cy="17" r="1.3"/><path d="M9 7h11M9 12h11M9 17h11"/>',
  numbering: '<path d="M4 5h1.5v4M4 9h3M4 14.5c0-1 2.6-1.2 2.6 0 0 .9-2.6 1.8-2.6 3h2.8M10 7h10M10 12h10M10 17h10"/>',
  multilevel: '<path d="M4 6h2M9 6h11M6 12h2M11 12h9M8 18h2M13 18h7"/>',
};
const icon = (name) => `<svg viewBox="0 0 24 24" aria-hidden="true">${ICONS[name]}</svg>`;

const last = { color: "C00000", highlight: "yellow" };
const ui = { toggles: {} }; // controls refreshed when the selection moves
const qat = {};

/** The small corner button of a group that opens its dialog. */
function launcher(tip, run) {
  return btn(`<svg viewBox="0 0 14 14" aria-hidden="true">${ICONS.launch}</svg>`, tip, run, "launch");
}

/* ---------- building blocks ---------- */

function btn(content, tip, onClick, cls = "fbtn") {
  const b = document.createElement("button");
  b.className = cls;
  b.innerHTML = content;
  b.title = tip;
  b.addEventListener("mousedown", (e) => e.preventDefault()); // the text keeps its selection
  b.addEventListener("click", onClick);
  return b;
}

function cmd(name, label, tip, onClick) {
  const b = btn(`${icon(name)}<span>${label}</span>`, tip, onClick, "cmd");
  return b;
}

function split(main, tip, menuTip, onMain, onMenu) {
  const wrap = document.createElement("span");
  wrap.className = "split";
  const a = btn(main, tip, onMain);
  const b = btn(icon("arrow"), menuTip, () => onMenu(wrap), "fbtn arrow");
  wrap.append(a, b);
  return { wrap, main: a };
}

function menu(anchor, items) {
  popover(anchor, (pop) => {
    pop.classList.add("border-pop");
    for (const it of items) {
      const b = document.createElement("button");
      b.className = "menu-item";
      if (it.html) b.innerHTML = it.html;
      else b.textContent = it.label;
      if (it.current) b.setAttribute("aria-current", "true");
      b.addEventListener("mousedown", (e) => e.preventDefault());
      b.addEventListener("click", () => {
        closePop();
        it.run();
      });
      pop.append(b);
    }
  });
}

const colorBar = (b, hex) => b.style.setProperty("--bar", hex ? `#${hex}` : "transparent");
const group = (cls, label, ...rows) => {
  const g = document.createElement("div");
  g.className = `group ${cls}`;
  g.append(...rows);
  g.insertAdjacentHTML("beforeend", `<span class="label">${label}</span>`);
  return g;
};
const row = (...items) => {
  const r = document.createElement("div");
  r.className = "frow";
  r.append(...items);
  return r;
};

/* ---------- Clipboard ---------- */

export function clipboardGroup() {
  const cmds = document.createElement("div");
  cmds.className = "cmds";
  const pasteBox = document.createElement("span");
  pasteBox.className = "paste-split";
  const arrow = btn(icon("arrow"), t("edit.paste.menu"), () =>
    menu(pasteBox, [
      { label: t("scribe.paste.keep"), run: () => clipboard("paste") },
      { label: t("scribe.paste.text"), run: () => clipboard("paste", true) },
    ]),
    "paste-arrow",
  );
  pasteBox.append(cmd("paste", t("edit.paste"), `${t("edit.paste")} (Ctrl+V)`, () => clipboard("paste")), arrow);
  const stack = document.createElement("div");
  stack.className = "stack";
  const painterBtn = cmd("painter", t("painter"), t("scribe.painter.tip"), (e) => {
    // Second click of a double click keeps it on; a click on an active painter stops it
    if (e.detail === 2) startPainter(true);
    else if (painterActive()) stopPainter();
    else startPainter(false);
  });
  painterBtn.setAttribute("aria-pressed", String(painterActive()));
  ui.painter = painterBtn;
  stack.append(
    cmd("cut", t("edit.cut"), `${t("edit.cut")} (Ctrl+X)`, () => clipboard("cut")),
    cmd("copy", t("edit.copy"), `${t("edit.copy")} (Ctrl+C)`, () => clipboard("copy")),
    painterBtn,
  );
  for (const b of stack.children) b.classList.add("small");
  cmds.append(pasteBox, stack);
  return group("clipgroup", t("group.clipboard"), cmds);
}

/* ---------- Font ---------- */

function combo(box, values, tip, pick, look = () => ({})) {
  const wrap = document.createElement("span");
  wrap.className = "combo";
  const arrow = btn(icon("arrow"), tip, () =>
    popover(wrap, (pop) => {
      pop.classList.add("combo-pop");
      for (const v of values) {
        const item = document.createElement("button");
        item.className = "menu-item";
        item.textContent = String(v);
        Object.assign(item.style, look(v));
        if (String(v) === box.value) item.setAttribute("aria-current", "true");
        item.addEventListener("mousedown", (e) => e.preventDefault());
        item.addEventListener("click", () => {
          closePop();
          box.value = String(v);
          pick();
        });
        pop.append(item);
      }
      pop.querySelector("[aria-current]")?.scrollIntoView({ block: "center" });
    }),
    "fbtn arrow",
  );
  box.addEventListener("focus", () => box.select());
  wrap.append(box, arrow);
  return wrap;
}

export function fontGroup() {
  const fontBox = Object.assign(document.createElement("input"), { className: "fontname", title: t("fmt.font.tip") });
  const sizeBox = Object.assign(document.createElement("input"), { className: "fontsize", title: t("fmt.size.tip"), inputMode: "decimal" });
  // Typed values: any font name is kept (substituted when missing, XCT-FNT-002); sizes 1–1638.
  const commitFont = () => {
    const v = fontBox.value.trim();
    if (v && v !== formatAt().font) setMark("font", v === baseFormat().font ? null : { family: v });
    else focus();
  };
  const commitSize = () => {
    const v = Math.round(Number(sizeBox.value.replace(",", ".")) * 2) / 2;
    if (v >= 1 && v <= 1638) {
      if (v !== formatAt().size) setMark("size", v === baseFormat().size ? null : { pt: v });
      else focus();
    } else {
      refresh();
      focus();
    }
  };
  for (const [box, commit] of [[fontBox, commitFont], [sizeBox, commitSize]]) {
    box.addEventListener("change", commit);
    box.addEventListener("keydown", (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        commit();
      } else if (e.key === "Escape") {
        refresh();
        focus();
      }
    });
  }
  const toggles = {
    bold: btn("<b>G</b>", `${t("fmt.bold")} (Ctrl+B)`, () => toggle("bold")),
    italic: btn("<i>C</i>", `${t("fmt.italic")} (Ctrl+I)`, () => toggle("italic")),
    strike: btn("<s>ab</s>", t("fmt.strike"), () => toggle("strike")),
    sub: btn('<span class="xs">x<sub>2</sub></span>', `${t("scribe.sub")} (Ctrl+=)`, () => toggleScript("sub")),
    super: btn('<span class="xs">x<sup>2</sup></span>', `${t("scribe.super")} (Ctrl+Shift++)`, () => toggleScript("super")),
  };
  if (t("fmt.bold.letter") === "B") {
    toggles.bold.innerHTML = "<b>B</b>";
    toggles.italic.innerHTML = "<i>I</i>";
  }
  const under = split(t("fmt.bold.letter") === "B" ? "<u>U</u>" : "<u>S</u>", `${t("fmt.underline")} (Ctrl+U)`, t("scribe.underline.menu"), () => toggleUnderline("single"), (anchor) =>
    menu(anchor, UNDERLINES.map((u) => ({
      html: `<span class="u-sample" data-u="${u}">${t(`scribe.underline.${u}`)}</span>`,
      current: formatAt().underline === u,
      run: () => toggleUnderline(u),
    }))),
  );
  toggles.underline = under.main;
  const hl = split(icon("highlight"), t("scribe.highlight.tip"), t("scribe.highlight.menu"), () => setMark("highlight", formatAt().highlight === last.highlight ? null : { color: last.highlight }), (anchor) =>
    popover(anchor, (pop) => {
      const grid = document.createElement("div");
      grid.className = "pal-grid hl-grid";
      for (const [name, hex] of Object.entries(HIGHLIGHTS)) {
        const b = document.createElement("button");
        b.className = "swatch";
        b.style.background = `#${hex}`;
        b.title = t(`scribe.hl.${name}`);
        b.addEventListener("mousedown", (e) => e.preventDefault());
        b.addEventListener("click", () => {
          closePop();
          last.highlight = name;
          colorBar(hl.main, hex);
          setMark("highlight", { color: name });
        });
        grid.append(b);
      }
      const none = document.createElement("button");
      none.className = "pal-auto";
      none.textContent = t("scribe.highlight.none");
      none.addEventListener("mousedown", (e) => e.preventDefault());
      none.addEventListener("click", () => {
        closePop();
        setMark("highlight", null);
      });
      pop.append(grid, none);
    }),
  );
  const color = split(icon("color"), t("fmt.color.tip"), t("fmt.color.menu"), () => setMark("color", { hex: last.color }), (anchor) =>
    popover(anchor, (pop) =>
      palette(pop, {
        autoLabel: t("fmt.color.auto"),
        onPick: (hex) => {
          if (hex) {
            last.color = hex;
            colorBar(color.main, hex);
          }
          setMark("color", hex ? { hex } : null);
        },
      }),
    ),
  );
  for (const s of [hl, color]) s.main.classList.add("bar");
  colorBar(hl.main, HIGHLIGHTS[last.highlight]);
  colorBar(color.main, last.color);
  // The palette's buttons take the focus away from the text: keep the selection instead
  for (const el of [hl.wrap, color.wrap]) el.addEventListener("mousedown", (e) => e.target.closest("button") && e.preventDefault());

  const r1 = row(
    combo(fontBox, FONT_NAMES, t("fmt.font.menu"), commitFont, (name) => ({ fontFamily: fontStack(name), fontSize: "14px" })),
    combo(sizeBox, SIZES, t("fmt.size.menu"), commitSize),
    btn(icon("grow"), `${t("fmt.grow.tip")} (Ctrl+Shift+>)`, () => stepSize(1)),
    btn(icon("shrink"), `${t("fmt.shrink.tip")} (Ctrl+<)`, () => stepSize(-1)),
    btn(icon("clear"), `${t("scribe.clear")} (Ctrl+Space)`, () => clearFormatting(true)),
  );
  const r2 = row(toggles.bold, toggles.italic, under.wrap, toggles.strike, toggles.sub, toggles.super, hl.wrap, color.wrap);
  Object.assign(ui, { fontBox, sizeBox });
  Object.assign(ui.toggles, toggles);
  refresh();
  const g = group("fontgroup", t("group.font"), r1, r2);
  g.append(launcher(`${t("scribe.fd.title")} (Ctrl+D)`, () => openFontDialog()));
  return g;
}

/* ---------- Paragraph ---------- */

export function paragraphGroup() {
  const toggles = {
    left: btn(icon("left"), `${t("fmt.align.left")} (Ctrl+L)`, () => align("left")),
    center: btn(icon("center"), `${t("fmt.align.center")} (Ctrl+E)`, () => align("center")),
    right: btn(icon("right"), `${t("fmt.align.right")} (Ctrl+R)`, () => align("right")),
    justify: btn(icon("justify"), `${t("scribe.justify")} (Ctrl+J)`, () => align("justify")),
    marks: btn('<span class="pilcrow-btn">¶</span>', `${t("scribe.marks")} (Ctrl+Shift+8)`, () => {
      toggleMarks();
      refresh();
    }),
  };
  // Lists (PAG-LST-001/003/006): main part toggles with the last format, the arrow shows the library
  const sample = (spec, n) => spec.text.replace("%1", formatNumber(n, spec.fmt));
  const bullets = split(icon("bullets"), `${t("scribe.list.bullets")} (Ctrl+Shift+L)`, t("scribe.list.bullets.menu"), () => toggleList("bullet"), (anchor) =>
    libraryMenu(anchor, [
      ...BULLETS.map((g) => ({ html: `<span class="lib-bullet">${g}</span>`, current: listAt()?.kind === "bullet" && g === lastList.bullet, run: () => toggleList("bullet", g) })),
    ], [{ label: t("scribe.list.none"), run: () => listAt()?.kind === "bullet" && toggleList("bullet") }]),
  );
  const numbering = split(icon("numbering"), t("scribe.list.numbering"), t("scribe.list.numbering.menu"), () => toggleList("number"), (anchor) => {
    const at = listAt();
    const extra = [{ label: t("scribe.list.none"), run: () => at?.kind === "number" && toggleList("number") }];
    if (at?.kind === "number") extra.push({ label: t("scribe.list.restart"), run: () => restartNumbering(1) }, { label: t("scribe.list.continue"), run: continueNumbering }, { label: t("scribe.list.value"), run: openSetValue });
    libraryMenu(anchor, NUMBERS.map((spec) => ({ html: `<span class="lib-num">${[1, 2, 3].map((n) => `<i>${sample(spec, n)}</i>`).join("")}</span>`, run: () => toggleList("number", spec) })), extra);
  });
  const multi = btn(`${icon("multilevel")}<svg class="mini-arrow" viewBox="0 0 24 24" aria-hidden="true">${ICONS.arrow}</svg>`, t("scribe.list.multi"), () =>
    libraryMenu(multi, MULTILEVEL.map((m) => ({ html: `<span class="lib-multi">${m.sample.map((x, i) => `<i style="padding-left:${i * 10}px">${x} ——</i>`).join("")}</span>`, run: () => toggleList("multi", m) })), [
      { label: t("scribe.list.adjust"), run: () => listAt() && openAdjustIndents() },
    ]),
  );
  multi.classList.add("with-arrow");
  const r0 = row(bullets.wrap, numbering.wrap, multi);
  const r1 = row(
    btn(icon("outdent"), `${t("scribe.indent.less")} (Ctrl+Shift+M)`, () => indent(-1)),
    btn(icon("indent"), `${t("scribe.indent.more")} (Ctrl+M)`, () => indent(1)),
    toggles.marks,
  );
  // Line and paragraph spacing (PAG-PAR-003/004): the reference's menu
  const spacingBtn = btn(`${icon("spacing")}<svg class="mini-arrow" viewBox="0 0 24 24" aria-hidden="true">${ICONS.arrow}</svg>`, t("scribe.spacing.tip"), () => {
    const f = paragraphFormat();
    const items = [1, 1.15, 1.5, 2, 2.5, 3].map((m) => ({
      label: m.toLocaleString(document.documentElement.lang, { minimumFractionDigits: 1 }),
      current: f.lineRule === "auto" && f.line === Math.round(m * 240),
      run: () => lineSpacing(m),
    }));
    items.push({ label: t("scribe.spacing.options"), run: openParagraphDialog });
    items.push({ label: t(f.before ? "scribe.spacing.before.remove" : "scribe.spacing.before.add"), run: () => toggleSpace("before") });
    items.push({ label: t(f.after ? "scribe.spacing.after.remove" : "scribe.spacing.after.add"), run: () => toggleSpace("after") });
    menu(spacingBtn, items);
  });
  spacingBtn.classList.add("with-arrow");
  const r2 = row(toggles.left, toggles.center, toggles.right, toggles.justify, spacingBtn);
  Object.assign(ui.toggles, toggles);
  ui.toggles.bullets = bullets.main;
  ui.toggles.numbering = numbering.main;
  refresh();
  const top = document.createElement("div");
  top.className = "frow";
  top.append(r0, r1);
  r0.classList.add("list-row");
  const g = group("fontgroup", t("group.paragraph"), top, r2);
  g.append(launcher(t("scribe.pd.title"), () => openParagraphDialog()));
  return g;
}

/** A library of list formats in a grid, with commands below it. */
function libraryMenu(anchor, tiles, items) {
  popover(anchor, (pop) => {
    pop.classList.add("border-pop", "lib-pop");
    const grid = document.createElement("div");
    grid.className = "lib-grid";
    for (const it of tiles) {
      const b = document.createElement("button");
      b.className = "lib-item";
      b.innerHTML = it.html;
      if (it.current) b.setAttribute("aria-current", "true");
      b.addEventListener("mousedown", (e) => e.preventDefault());
      b.addEventListener("click", () => {
        closePop();
        it.run();
      });
      grid.append(b);
    }
    pop.append(grid);
    for (const it of items) {
      const b = document.createElement("button");
      b.className = "menu-item";
      b.textContent = it.label;
      b.addEventListener("mousedown", (e) => e.preventDefault());
      b.addEventListener("click", () => {
        closePop();
        it.run();
      });
      pop.append(b);
    }
  });
}

/* ---------- state of the buttons ---------- */

function refresh() {
  if (!getState()) return; // the ribbon is built before the page
  const f = formatAt();
  if (ui.fontBox?.isConnected && document.activeElement !== ui.fontBox) ui.fontBox.value = f.font ?? "";
  if (ui.sizeBox?.isConnected && document.activeElement !== ui.sizeBox) ui.sizeBox.value = f.size === undefined ? "" : String(f.size);
  const on = {
    bold: f.bold, italic: f.italic, strike: f.strike, underline: Boolean(f.underline),
    sub: f.script === "sub", super: f.script === "super",
    left: f.align === "left", center: f.align === "center", right: f.align === "right", justify: f.align === "justify",
    marks: marksShown(),
    bullets: listAt()?.kind === "bullet",
    numbering: listAt()?.kind === "number",
  };
  for (const [k, b] of Object.entries(ui.toggles)) if (b.isConnected) b.setAttribute("aria-pressed", String(Boolean(on[k])));
}

function refreshQat() {
  for (const [kind, ok] of [["undo", canUndo()], ["redo", canRedo()]]) {
    const b = qat[kind];
    if (!b) continue;
    b.disabled = !ok;
    b.title = `${t(`edit.${kind}`)} (${kind === "undo" ? "Ctrl+Z" : "Ctrl+Y"})`;
  }
}

function buildQat() {
  const box = document.createElement("span");
  box.className = "qat";
  for (const kind of ["undo", "redo"]) {
    const b = document.createElement("button");
    b.className = "qat-btn";
    b.innerHTML = icon(kind);
    b.setAttribute("aria-label", t(`edit.${kind}`));
    b.addEventListener("mousedown", (e) => e.preventDefault());
    b.addEventListener("click", () => runUndo(kind === "redo"));
    qat[kind] = b;
    box.append(b);
  }
  document.querySelector(".band").append(box);
  refreshQat();
}

let pending = 0;
export function initHome() {
  buildQat();
  onPainter((on) => ui.painter?.setAttribute("aria-pressed", String(on)));
  refresh(); // the groups were built before the page was ready
  onChange(() => {
    // Several transactions can arrive in one frame (typing fast): refresh once.
    cancelAnimationFrame(pending);
    pending = requestAnimationFrame(() => {
      refresh();
      refreshQat();
    });
  });
}
