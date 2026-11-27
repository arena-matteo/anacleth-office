// Anacleth Table: the artwork of icon sets and data bars (GRD-FMT-023, 025). The icons are
// the product's own drawings; only the meaning of each set (names as files store them, icon
// 0 = lowest category) follows the file format.

const G = "#3e9b4f"; // high
const LG = "#94bf3a";
const Y = "#e8b423"; // middle
const O = "#e8793b";
const R = "#d2453b"; // low
const GR = "#8c8c8c";
const BK = "#3a3a3a";
const PINK = "#e9a3a0";

const arrow = (angle, color) =>
  `<path d="M8 1.5 13.6 7.6H10.2V14.5H5.8V7.6H2.4Z" fill="${color}" transform="rotate(${angle} 8 8)"/>`;
const dot = (color) => `<circle cx="8" cy="8" r="6" fill="${color}" stroke="rgba(0,0,0,.25)" stroke-width=".8"/>`;
const rimmed = (color) => `<rect x="1" y="1" width="14" height="14" rx="3.5" fill="${BK}"/><circle cx="8" cy="8" r="4.8" fill="${color}"/>`;
const flag = (color) => `<path d="M3 1.5v13" stroke="${BK}" stroke-width="1.4"/><path d="M3.7 2.2h9.6l-2.6 3.3 2.6 3.3H3.7z" fill="${color}"/>`;
const signs = [
  `<path d="M8 1.5 14.5 8 8 14.5 1.5 8z" fill="${R}"/>`,
  `<path d="M8 1.8 14.8 13.8H1.2z" fill="${Y}"/>`,
  dot(G),
];
const mark = (i, color, circled) => {
  const line = circled ? "#fff" : color;
  const shapes = [
    `<path d="M5.3 5.3l5.4 5.4M10.7 5.3l-5.4 5.4" stroke="${line}" stroke-width="2.1" stroke-linecap="round"/>`,
    `<path d="M8 3.8v5.3" stroke="${line}" stroke-width="2.2" stroke-linecap="round"/><circle cx="8" cy="12" r="1.25" fill="${line}"/>`,
    `<path d="M4.4 8.3l2.4 2.5 4.8-5.3" fill="none" stroke="${line}" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>`,
  ];
  return (circled ? `<circle cx="8" cy="8" r="6.8" fill="${color}"/>` : "") + shapes[i];
};
const bars = (filled, total = 4) =>
  Array.from({ length: total }, (_, i) => {
    const h = 4 + i * 3;
    return `<rect x="${1.5 + i * 3.4}" y="${14.5 - h}" width="2.6" height="${h}" rx=".5" fill="${i < filled ? "#4a78b5" : "#d4d4d4"}"/>`;
  }).join("");
const quarter = (n) => {
  const ring = `<circle cx="8" cy="8" r="6.3" fill="#fff" stroke="${BK}" stroke-width="1.2"/>`;
  if (n === 0) return ring;
  if (n === 4) return `<circle cx="8" cy="8" r="6.3" fill="${BK}" stroke="${BK}" stroke-width="1.2"/>`;
  const a = (n / 4) * 2 * Math.PI;
  const x = 8 + 6.3 * Math.sin(a);
  const y = 8 - 6.3 * Math.cos(a);
  return `${ring}<path d="M8 8V1.7A6.3 6.3 0 ${n > 2 ? 1 : 0} 1 ${x.toFixed(2)} ${y.toFixed(2)}Z" fill="${BK}"/>`;
};

/** Each set's icons, lowest category first. */
export const ICON_SETS = {
  "3Arrows": [arrow(180, R), arrow(90, Y), arrow(0, G)],
  "3ArrowsGray": [arrow(180, GR), arrow(90, GR), arrow(0, GR)],
  "3Flags": [flag(R), flag(Y), flag(G)],
  "3TrafficLights1": [dot(R), dot(Y), dot(G)],
  "3TrafficLights2": [rimmed(R), rimmed(Y), rimmed(G)],
  "3Signs": signs,
  "3Symbols": [mark(0, R, true), mark(1, Y, true), mark(2, G, true)],
  "3Symbols2": [mark(0, R, false), mark(1, Y, false), mark(2, G, false)],
  "4Arrows": [arrow(180, R), arrow(135, Y), arrow(45, Y), arrow(0, G)],
  "4ArrowsGray": [arrow(180, GR), arrow(135, GR), arrow(45, GR), arrow(0, GR)],
  "4RedToBlack": [dot(BK), dot(GR), dot(PINK), dot(R)],
  "4Rating": [bars(1), bars(2), bars(3), bars(4)],
  "4TrafficLights": [dot(BK), dot(R), dot(Y), dot(G)],
  "5Arrows": [arrow(180, R), arrow(135, O), arrow(90, Y), arrow(45, LG), arrow(0, G)],
  "5ArrowsGray": [arrow(180, GR), arrow(135, GR), arrow(90, GR), arrow(45, GR), arrow(0, GR)],
  "5Rating": [bars(0), bars(1), bars(2), bars(3), bars(4)],
  "5Quarters": [quarter(0), quarter(1), quarter(2), quarter(3), quarter(4)],
};

/** Sets grouped as the gallery shows them. */
export const ICON_GROUPS = {
  directional: ["3Arrows", "3ArrowsGray", "4Arrows", "4ArrowsGray", "5Arrows", "5ArrowsGray"],
  shapes: ["3TrafficLights1", "3TrafficLights2", "3Signs", "4TrafficLights", "4RedToBlack"],
  indicators: ["3Symbols", "3Symbols2", "3Flags"],
  ratings: ["4Rating", "5Rating", "5Quarters"],
};

const svg = (body, w = 16, h = 16, extra = "") =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"${extra}>${body}</svg>`;
const uri = (s) => `url("data:image/svg+xml,${encodeURIComponent(s)}")`;

/** The icon as an SVG string (for <img>/innerHTML) … */
export function iconSvg(set, index) {
  return svg(ICON_SETS[set]?.[index] ?? "");
}
/** … and as a CSS image. */
export const iconCss = (set, index) => uri(iconSvg(set, index));

/** `hex` mixed with white (amount 0–1 of white). */
function lighter(hex, amount) {
  const n = parseInt(hex, 16);
  const mix = (v) => Math.round(v + (255 - v) * amount);
  return `#${[mix(n >> 16), mix((n >> 8) & 255), mix(n & 255)].map((v) => v.toString(16).padStart(2, "0")).join("")}`;
}

/** A data bar as a CSS image stretched over the cell: {start, end, color, gradient, border, axis}. */
export function barCss(bar) {
  const w = Math.max(0, bar.end - bar.start);
  // Gradient bars fade away from the axis (or from the left edge)
  const reversed = bar.axis != null && bar.end <= bar.axis && bar.start < bar.axis;
  const strong = `#${bar.color}`;
  const fade = bar.gradient ? lighter(bar.color, 0.85) : strong;
  const [a, b] = reversed ? [fade, strong] : [strong, fade];
  const stroke = bar.border ? ` stroke="#${bar.border}" stroke-width="1" vector-effect="non-scaling-stroke"` : "";
  const axis = bar.axis != null ? `<line x1="${bar.axis}" x2="${bar.axis}" y1="0" y2="10" stroke="#000" stroke-width="1" stroke-dasharray="1.5 1.5" vector-effect="non-scaling-stroke"/>` : "";
  const body = `<defs><linearGradient id="g"><stop offset="0" stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient></defs>${w > 0 ? `<rect x="${bar.start}" y="0" width="${w}" height="10" fill="url(#g)"${stroke}/>` : ""}${axis}`;
  return uri(svg(body, 100, 10, ' preserveAspectRatio="none"'));
}

let uid = 0; // inline SVGs share the page: each gradient needs its own id

/** A small sample of a color scale (2 or 3 colors) for galleries and the rules list. */
export function scaleSample(colors) {
  const id = `cfs${++uid}`;
  const stops = colors.map((c, i) => `<stop offset="${i / (colors.length - 1)}" stop-color="#${c}"/>`).join("");
  return svg(`<defs><linearGradient id="${id}">${stops}</linearGradient></defs><rect x=".5" y=".5" width="39" height="15" rx="2" fill="url(#${id})" stroke="rgba(0,0,0,.2)"/>`, 40, 16);
}

/** A small sample of a data bar. */
export function barSample(color, gradient) {
  const id = `cfb${++uid}`;
  const fade = gradient ? lighter(color, 0.85) : `#${color}`;
  const rows = [26, 16, 34]
    .map((w, i) => `<rect x="2" y="${2 + i * 4.6}" width="${w}" height="3.4" fill="url(#${id})"/>`)
    .join("");
  return svg(`<defs><linearGradient id="${id}"><stop offset="0" stop-color="#${color}"/><stop offset="1" stop-color="${fade}"/></linearGradient></defs><rect x=".5" y=".5" width="39" height="15" rx="2" fill="#fffef9" stroke="rgba(0,0,0,.2)"/>${rows}`, 40, 16);
}

/** A row with every icon of a set, lowest to highest. */
export function setSample(set) {
  return (ICON_SETS[set] ?? []).map((_, i) => iconSvg(set, i)).join("");
}
