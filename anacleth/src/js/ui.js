// Building blocks shared by the editors: popover cards, the colour palette, font names.
// (Extracted from Table's format.js and table.js when Scribe started, stage 7a.)
import { t } from "./i18n.js";

/** Where the keyboard focus goes back after a popover closes with Esc (the grid, the page). */
let focusHome = () => document.querySelector(".grid-wrap, .ProseMirror")?.focus();
export function setFocusHome(fn) {
  focusHome = fn;
}

// Font names as files store them -> what the browser draws (metric-compatible open fonts
// first after the original, XCT-FNT-002: the name is kept, the look is substituted).
const FONT_STACKS = {
  Calibri: 'Calibri, Carlito, "Liberation Sans", sans-serif',
  Cambria: 'Cambria, Caladea, "Liberation Serif", serif',
  Arial: 'Arial, "Liberation Sans", Arimo, sans-serif',
  Helvetica: 'Helvetica, Arial, "Liberation Sans", sans-serif',
  "Times New Roman": '"Times New Roman", "Liberation Serif", Tinos, serif',
  "Courier New": '"Courier New", "Liberation Mono", Cousine, monospace',
  Verdana: 'Verdana, "DejaVu Sans", sans-serif',
  Georgia: 'Georgia, "DejaVu Serif", serif',
  Tahoma: 'Tahoma, "DejaVu Sans", sans-serif',
  "Trebuchet MS": '"Trebuchet MS", "DejaVu Sans", sans-serif',
  "Segoe UI": '"Segoe UI", "Noto Sans", sans-serif',
};
/** Fonts not in the list: the name first, then a generic family guessed from the name. */
export const fontStack = (name) =>
  FONT_STACKS[name] ??
  (/mono|courier|consol|code/i.test(name)
    ? `"${name}", "Liberation Mono", monospace`
    : /serif|times|georgia|cambria|garamond|book|palatino|roman|caladea|tinos|baskerville|bodoni|minion/i.test(name) && !/sans/i.test(name)
      ? `"${name}", "Liberation Serif", serif`
      : `"${name}", "Liberation Sans", sans-serif`);
export const FONT_NAMES = Object.keys(FONT_STACKS);

export const THEME = ["FFFFFF", "000000", "E7E6E6", "44546A", "4472C4", "ED7D31", "A5A5A5", "FFC000", "5B9BD5", "70AD47"];
export const STANDARD = ["C00000", "FF0000", "FFC000", "FFFF00", "92D050", "00B050", "00B0F0", "0070C0", "002060", "7030A0"];
// Rows of the theme palette as in the reference: base, lighter 80/60/40 %, darker 25/50 %
export const TINTS = [0, 0.8, 0.6, 0.4, -0.25, -0.5];

/** Same lightening/darkening as the core uses for theme tints (HSL). */
export function tint(hex, amount) {
  if (!amount) return hex;
  const n = parseInt(hex, 16);
  let [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((x) => x / 255);
  const max = Math.max(r, g, b), min = Math.min(r, g, b);
  let h = 0, s = 0, l = (max + min) / 2;
  if (max !== min) {
    const d = max - min;
    s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    h = max === r ? (g - b) / d + (g < b ? 6 : 0) : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
    h /= 6;
  }
  l = amount < 0 ? l * (1 + amount) : l * (1 - amount) + amount;
  const hue = (p, q, x) => {
    if (x < 0) x += 1;
    if (x > 1) x -= 1;
    if (x < 1 / 6) return p + (q - p) * 6 * x;
    if (x < 1 / 2) return q;
    if (x < 2 / 3) return p + (q - p) * (2 / 3 - x) * 6;
    return p;
  };
  if (s === 0) [r, g, b] = [l, l, l];
  else {
    const q = l < 0.5 ? l * (1 + s) : l + s - l * s;
    const p = 2 * l - q;
    [r, g, b] = [hue(p, q, h + 1 / 3), hue(p, q, h), hue(p, q, h - 1 / 3)];
  }
  return [r, g, b].map((x) => Math.round(x * 255).toString(16).padStart(2, "0")).join("").toUpperCase();
}

let openPop = null;
export function closePop() {
  openPop?.remove();
  openPop = null;
  document.removeEventListener("mousedown", outside, true);
}
function outside(e) {
  if (openPop && !openPop.contains(e.target)) closePop();
}

/** A small card under `anchor` with the given content. */
export function popover(anchor, build) {
  closePop();
  const pop = document.createElement("div");
  pop.className = "card popover";
  build(pop);
  document.body.append(pop);
  // An element, or a point {x, y} (context menus)
  const r = anchor.getBoundingClientRect ? anchor.getBoundingClientRect() : { left: anchor.x, top: anchor.y, bottom: anchor.y };
  const left = Math.min(r.left, window.innerWidth - pop.offsetWidth - 8);
  // Above the anchor when there is no room below (the sheet tabs sit at the bottom)
  const h = pop.offsetHeight;
  const top = r.bottom + 4 + h > window.innerHeight - 8 ? Math.max(8, r.top - h - 4) : r.bottom + 4;
  Object.assign(pop.style, { left: `${Math.max(8, left)}px`, top: `${top}px` });
  openPop = pop;
  setTimeout(() => document.addEventListener("mousedown", outside, true));
  pop.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      closePop();
      focusHome();
    }
  });
}

export function palette(pop, { autoLabel, onPick }) {
  const auto = document.createElement("button");
  auto.className = "pal-auto";
  auto.textContent = autoLabel;
  auto.addEventListener("click", () => {
    closePop();
    onPick(null);
  });
  pop.append(auto);
  const swatch = (hex, title) => {
    const b = document.createElement("button");
    b.className = "swatch";
    b.style.background = `#${hex}`;
    b.title = title ?? `#${hex}`;
    b.addEventListener("click", () => {
      closePop();
      onPick(hex);
    });
    return b;
  };
  const grid = document.createElement("div");
  grid.className = "pal-grid";
  for (const amount of TINTS) for (const base of THEME) grid.append(swatch(tint(base, amount)));
  pop.append(Object.assign(document.createElement("div"), { className: "pal-label", textContent: t("fmt.colors.theme") }), grid);
  const std = document.createElement("div");
  std.className = "pal-grid";
  for (const hex of STANDARD) std.append(swatch(hex));
  pop.append(Object.assign(document.createElement("div"), { className: "pal-label", textContent: t("fmt.colors.standard") }), std);
  const more = document.createElement("label");
  more.className = "pal-more";
  more.innerHTML = `<input type="color" value="#4472c4"> <span>${t("fmt.colors.more")}</span>`;
  more.firstChild.addEventListener("change", (e) => {
    closePop();
    onPick(e.target.value.slice(1).toUpperCase());
  });
  pop.append(more);
}

