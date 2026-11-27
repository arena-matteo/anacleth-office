// Responsive ribbon: when the window is too narrow for the groups of a tab, the groups on the
// right first drop the labels of their commands (icons stay, with a tooltip), then fold into
// one button that opens the group in a flyout panel, as office suites do.
import { logger } from "./log.js";

const log = logger("ribbon");
let flyout = null; // {panel, group, button}
let lastWidth = -1;

const groupsEl = () => document.getElementById("groups");
const overflowing = (el) => el.scrollWidth > el.clientWidth + 1;
const groupsOf = (el) => [...el.children].filter((g) => g.classList.contains("group") && !g.classList.contains("fold-btn"));

/** Gives every command whose label may disappear a tooltip with that label. */
function keepTooltips(g) {
  for (const b of g.querySelectorAll(".cmd")) {
    const label = b.querySelector("span")?.textContent?.trim();
    if (label && !b.title) b.title = label;
  }
}

function closeFlyout() {
  if (!flyout) return;
  const { panel, group, button } = flyout;
  flyout = null;
  group.classList.add("folded");
  button.after(group);
  button.setAttribute("aria-expanded", "false");
  panel.remove();
  document.removeEventListener("mousedown", outside, true);
  document.removeEventListener("keydown", onEsc, true);
}

function outside(e) {
  if (!flyout) return;
  const t = e.target;
  // Menus and dialogs opened from the flyout's own commands do not close it
  if (flyout.panel.contains(t) || flyout.button.contains(t) || t.closest?.(".popover, .overlay")) return;
  closeFlyout();
}

function onEsc(e) {
  if (e.key === "Escape" && flyout && !document.querySelector(".popover, .overlay")) {
    e.stopPropagation();
    closeFlyout();
  }
}

function openFlyout(button, group) {
  const same = flyout?.group === group;
  closeFlyout();
  if (same) return;
  const panel = document.createElement("div");
  panel.className = "ribbon-flyout";
  group.classList.remove("folded");
  panel.append(group);
  document.body.append(panel);
  const r = button.getBoundingClientRect();
  const left = Math.max(8, Math.min(r.left, window.innerWidth - panel.offsetWidth - 8));
  Object.assign(panel.style, { left: `${left}px`, top: `${r.bottom + 4}px` });
  flyout = { panel, group, button };
  button.setAttribute("aria-expanded", "true");
  setTimeout(() => {
    document.addEventListener("mousedown", outside, true);
    document.addEventListener("keydown", onEsc, true);
  });
}

// A generic "group of commands" icon for groups without one
const FALLBACK = '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="4" y="4" width="7" height="7" rx="1.5"/><rect x="13" y="4" width="7" height="7" rx="1.5"/><rect x="4" y="13" width="7" height="7" rx="1.5"/><rect x="13" y="13" width="7" height="7" rx="1.5"/></svg>';

/** The button a folded group shows instead of its commands. */
function foldButton(group) {
  const b = document.createElement("button");
  b.className = "group fold-btn";
  b.setAttribute("aria-haspopup", "true");
  b.setAttribute("aria-expanded", "false");
  const label = group.querySelector(":scope > .label")?.textContent ?? "";
  const icon = group.querySelector(".cmd svg, .fbtn:not(.arrow) svg");
  b.innerHTML = `<span class="fold-icon"></span><span class="fold-label"></span>`;
  if (icon) b.firstChild.append(icon.cloneNode(true));
  else b.firstChild.innerHTML = FALLBACK;
  b.querySelector(".fold-label").textContent = `${label} ⌄`;
  b.title = label;
  b.addEventListener("mousedown", (e) => e.preventDefault());
  b.addEventListener("click", () => openFlyout(b, group));
  return b;
}

/** Restores every group, then compacts and folds from the right until the tab fits. */
export function fitRibbon() {
  const el = groupsEl();
  if (!el) return;
  closeFlyout();
  el.querySelectorAll(".fold-btn").forEach((b) => b.remove());
  const groups = groupsOf(el);
  for (const g of groups) g.classList.remove("compact", "folded");
  if (!overflowing(el)) return;
  groups.forEach(keepTooltips);
  let compact = 0;
  let folded = 0;
  for (let i = groups.length - 1; i >= 0 && overflowing(el); i--) {
    groups[i].classList.add("compact");
    compact++;
  }
  // Fold from the right, but always keep the first group open
  for (let i = groups.length - 1; i >= 1 && overflowing(el); i--) {
    const g = groups[i];
    g.classList.remove("compact");
    g.classList.add("folded");
    g.before(foldButton(g));
    folded++;
  }
  // Folding may have freed room: give the labels back from the left while it still fits
  for (const g of groups) {
    if (!g.classList.contains("compact")) continue;
    g.classList.remove("compact");
    if (overflowing(el)) {
      g.classList.add("compact");
      break;
    }
    compact--;
  }
  log.debug(`ribbon fitted to ${el.clientWidth}px: ${compact} compact, ${folded} folded`);
}

/** Refits whenever the ribbon's width changes. */
export function watchRibbon() {
  const el = groupsEl();
  if (!el) return;
  new ResizeObserver(() => {
    const w = el.clientWidth;
    if (w === lastWidth) return;
    lastWidth = w;
    fitRibbon();
  }).observe(el);
}
