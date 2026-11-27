// Anacleth Table, Home tab: the Numbers group (GRD-NUM-001…, GRD-UI-002). Presets and the
// custom code are applied by the core to the selected range; the list shows the format of
// the active cell.
import { backend } from "./bridge.js";
import { markEdited } from "./files.js";
import { t } from "./i18n.js";
import { openFormatCells } from "./formatcells.js";
import { logger } from "./log.js";
import { applyUpdate, getActive, getRange, onSelectionSettled } from "./table.js";

const log = logger("numbers");
let locale = "en";
let box = null; // the <select>

/** Preset codes, in the reference's syntax; some depend on the regional format. */
function presets() {
  const it = locale === "it";
  return [
    ["general", "General"],
    ["number", "#,##0.00"],
    ["currency", it ? '"€" #,##0.00' : "$#,##0.00"],
    ["shortdate", "m/d/yyyy"],
    ["longdate", it ? "dddd d mmmm yyyy" : "dddd, mmmm d, yyyy"],
    ["time", "h:mm:ss"],
    ["percent", "0.00%"],
    ["scientific", "0.00E+00"],
    ["text", "@"],
  ];
}

export function setNumberLocale(code) {
  locale = code === "it" ? "it" : "en";
}

async function apply(code) {
  const g = getRange();
  try {
    applyUpdate(await backend.tableFormat(g, code));
    markEdited();
    log.debug(`format ${JSON.stringify(code)}`);
  } catch (e) {
    log.warn(`format failed: ${e}`);
  }
  await showFormatOf(getActive());
  document.querySelector(".grid-wrap")?.focus();
}

async function decimals(delta) {
  const g = getRange();
  const a = getActive();
  applyUpdate(await backend.tableDecimals(g, a.row, a.col, delta));
  markEdited();
  await showFormatOf(a);
  document.querySelector(".grid-wrap")?.focus();
}

async function showFormatOf(cell) {
  if (!box) return;
  const code = await backend.tableFormatOf(cell.row, cell.col).catch(() => "");
  const hit = presets().find(([, c]) => c === (code || "General"));
  box.value = hit ? hit[0] : "custom";
  box.title = code || "General";
}

function button(label, tip, onClick, cls = "") {
  const b = document.createElement("button");
  b.className = `mini ${cls}`;
  b.textContent = label;
  b.title = tip;
  b.addEventListener("click", onClick);
  return b;
}

/** The Numbers group for the ribbon. */
export function numbersGroup() {
  const it = locale === "it";
  const g = document.createElement("div");
  g.className = "group numgroup";
  box = document.createElement("select");
  box.className = "numfmt";
  box.title = t("num.list.tip");
  for (const [id] of presets()) box.add(new Option(t(`num.${id}`), id));
  box.add(new Option(t("num.custom"), "custom"));
  box.addEventListener("change", () => {
    if (box.value === "custom") {
      showFormatOf(getActive());
      openFormatCells("number");
    }
    else apply(presets().find(([id]) => id === box.value)[1]);
  });
  const row = document.createElement("div");
  row.className = "numrow";
  const dec = it ? "," : ".";
  row.append(
    button(it ? "€" : "$", t("num.currency.tip"), () => apply(presets()[2][1])),
    button("%", t("num.percent.tip"), () => apply("0%")),
    button("000", t("num.thousands.tip"), () => apply("#,##0")),
    button(`${dec}0→`, t("num.decplus.tip"), () => decimals(1)),
    button(`←${dec}0`, t("num.decminus.tip"), () => decimals(-1)),
  );
  g.append(box, row);
  g.insertAdjacentHTML("beforeend", `<span class="label">${t("group.number")}</span>`);
  showFormatOf(getActive());
  return g;
}

/** Shortcuts as in the reference: Ctrl+Shift+! number, $ currency, % percent, # date,
 *  ~ general, Ctrl+1 the Format Cells dialog. Physical keys, so they work on any keyboard layout. */
function onShortcut(e) {
  if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
  const p = Object.fromEntries(presets());
  let action = null;
  if (!e.shiftKey && e.code === "Digit1") action = () => openFormatCells();
  else if (e.shiftKey) {
    action = {
      Digit1: () => apply(p.number),
      Digit4: () => apply(p.currency),
      Digit5: () => apply("0%"),
      Digit3: () => apply(p.shortdate),
      Backquote: () => apply("General"),
    }[e.code];
  }
  const focus = document.activeElement;
  const typing = focus?.classList.contains("cell-editor") || focus?.id === "formula";
  if (!action || typing || document.querySelector(".overlay")) return;
  e.preventDefault();
  e.stopPropagation();
  action();
}

export function initNumbers(localeCode) {
  setNumberLocale(localeCode);
  onSelectionSettled(showFormatOf);
  document.addEventListener("keydown", onShortcut, true);
}
