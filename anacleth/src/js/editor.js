// Editor window shell for Scribe, Table and Slide: toolbar (activity viewer), ribbon, status bar. Table has its
// grid (milestone 2b) and file commands (2c); Scribe its text core (stage 7a); Slide arrives later.
import { backend } from "./bridge.js";
import { GLYPHS } from "./glyphs.js";
import { resolveLanguage, setLanguage, t } from "./i18n.js";
import { installGlobalHandlers, logger, watchStalls } from "./log.js";
import { initCondFmt, stylesGroup } from "./condfmt.js";
import { clipboardGroup, initEdit } from "./edit.js";
import { initFiles, markEdited, renderFileTab } from "./files.js";
import { alignGroup, fontGroup, initFormat } from "./format.js";
import { initFormatCells } from "./formatcells.js";
import { cellsGroup, initSizes } from "./sizes.js";
import { initNumbers, numbersGroup } from "./numbers.js";
import { initSheets } from "./sheets.js";
import { editingGroup, initEditTools, zoomGroup } from "./edittools.js";
import { initStructure } from "./structure.js";
import { initData, sortFilterGroup, windowGroup } from "./data.js";
import { fitRibbon, watchRibbon } from "./ribbonfit.js";
import { formulasGroups, initFormulas } from "./formulas.js";
import { dataToolsGroup, initValidation } from "./validation.js";
import { initTables, insertTablesGroup } from "./tables.js";
import { initCharts, insertChartsGroup } from "./charts.js";
import { fileGroups, initPrint, pageLayoutGroups } from "./print.js";
import { initTable } from "./table.js";
import * as scribe from "./scribe/main.js";
import { contextTab } from "./context.js";

const $ = (id) => document.getElementById(id);

// Ribbon tabs and groups per app (labels are the product's own; KB: GRD-UI-002, PAG-UI-002, DCK-UI-002)
const RIBBON = {
  scribe: {
    tabs: ["file", "home", "insert", "layout", "references", "review", "view"],
    groups: ["clipboard", "font", "paragraph", "styles", "editing"],
  },
  table: {
    tabs: ["file", "home", "insert", "layout", "formulas", "data", "review", "view"],
    groups: ["clipboard", "font", "alignment", "number", "styles", "cells", "editing"],
  },
  slide: {
    tabs: ["file", "home", "insert", "design", "transitions", "animations", "show", "review", "view"],
    groups: ["clipboard", "slides", "font", "drawing"],
  },
};

let app = "scribe";
let log = logger("editor");

function buildRibbon() {
  const tabs = $("tabs");
  tabs.innerHTML = "";
  RIBBON[app].tabs.forEach((name, i) => {
    const b = document.createElement("button");
    b.className = "tab";
    b.setAttribute("role", "tab");
    b.setAttribute("aria-selected", String(i === 1));
    b.textContent = t(`tab.${name}`);
    b.addEventListener("click", () => {
      log.debug(`ribbon tab ${name}`);
      contextPrev = null;
      tabs.querySelectorAll(".tab").forEach((x) => x.setAttribute("aria-selected", "false"));
      b.setAttribute("aria-selected", "true");
      renderGroups(name);
      fitRibbon();
    });
    tabs.append(b);
  });
  renderGroups(RIBBON[app].tabs[1]);
  fitRibbon();
  watchRibbon();
}

/* Contextual tabs (context.js): sets of tabs by key ("hf" header and footer, "table" tables) */
let contextPrev = null; // the normal tab selected before a contextual one was
const contextSets = new Map(); // key → [{label, build}]
function selectedTab() {
  return [...$("tabs").querySelectorAll(".tab")].find((x) => x.getAttribute("aria-selected") === "true") ?? null;
}
function renderContext(b, build) {
  const tabs = $("tabs");
  if (!b.classList.contains("context")) return;
  if (contextPrev === null) {
    const all = [...tabs.querySelectorAll(".tab:not(.context)")];
    contextPrev = Math.max(1, all.indexOf(selectedTab()));
  }
  tabs.querySelectorAll(".tab").forEach((x) => x.setAttribute("aria-selected", String(x === b)));
  $("groups").replaceChildren(...build());
  fitRibbon();
}
contextTab.set = (key, list, select = false) => {
  const tabs = $("tabs");
  const wasOn = [...tabs.querySelectorAll(`.tab.context[data-key="${key}"]`)].findIndex((x) => x.getAttribute("aria-selected") === "true");
  for (const x of tabs.querySelectorAll(`.tab.context[data-key="${key}"]`)) x.remove();
  contextSets.set(key, list);
  const made = list.map(({ label, build }, i) => {
    const b = document.createElement("button");
    b.className = "tab context";
    b.dataset.key = key;
    b.dataset.i = String(i);
    b.setAttribute("role", "tab");
    b.setAttribute("aria-selected", "false");
    b.textContent = label;
    b.addEventListener("click", () => renderContext(b, build));
    tabs.append(b);
    return b;
  });
  const pick = select ? made[0] : wasOn >= 0 ? made[Math.min(wasOn, made.length - 1)] : null;
  if (pick) renderContext(pick, list[made.indexOf(pick)].build);
};
contextTab.clear = (key) => {
  const tabs = $("tabs");
  const mine = [...tabs.querySelectorAll(`.tab.context[data-key="${key}"]`)];
  if (!mine.length) return;
  const wasOn = mine.some((x) => x.getAttribute("aria-selected") === "true");
  mine.forEach((x) => x.remove());
  contextSets.delete(key);
  if (wasOn) {
    const all = [...tabs.querySelectorAll(".tab:not(.context)")];
    const back = all[contextPrev ?? 1] ?? all[1];
    contextPrev = null;
    back?.click();
  } else if (!tabs.querySelector(".tab.context")) contextPrev = null;
};
/** Draws the selected contextual tab again (its state changed). */
contextTab.refresh = (key) => {
  const b = selectedTab();
  if (!b?.classList.contains("context") || (key && b.dataset.key !== key)) return;
  const set = contextSets.get(b.dataset.key);
  const entry = set?.[Number(b.dataset.i)];
  if (entry) renderContext(b, entry.build);
};
contextTab.show = (label, build) => contextTab.set("hf", [{ label, build }], true);
contextTab.hide = () => contextTab.clear("hf");

function placeholderGroup(name) {
  const el = document.createElement("div");
  el.className = "group";
  el.innerHTML = `<div class="soon"><i></i><i></i><i></i></div><span class="label">${t(`group.${name}`)}</span>`;
  el.title = t("editor.soon");
  return el;
}

/** Commands of the selected tab; tabs without commands yet show placeholders. */
function renderGroups(tab) {
  const groups = $("groups");
  if (app === "scribe" && tab === "file") {
    scribe.renderFileTab(groups).then(fitRibbon);
    return;
  }
  if (app === "table" && tab === "file") {
    renderFileTab(groups).then(() => {
      groups.append(...fileGroups());
      fitRibbon();
    });
    return;
  }
  if (app === "table" && tab === "layout") {
    groups.replaceChildren(...pageLayoutGroups());
    return;
  }
  groups.innerHTML = "";
  if (app === "scribe" && (tab === "layout" || tab === "insert" || tab === "view" || tab === "references")) {
    groups.replaceChildren(...scribe.tabGroups(tab));
    return;
  }
  if (app === "scribe" && tab === "home") {
    const build = { clipboard: scribe.clipboardGroup, font: scribe.fontGroup, paragraph: scribe.paragraphGroup, styles: scribe.stylesGroup, editing: scribe.editingGroup };
    for (const g of RIBBON.scribe.groups) groups.append(build[g] ? build[g]() : placeholderGroup(g));
    return;
  }
  if (app === "table" && tab === "view") {
    groups.append(zoomGroup(), windowGroup());
    return;
  }
  if (app === "table" && tab === "data") {
    groups.append(sortFilterGroup(), dataToolsGroup());
    return;
  }
  if (app === "table" && tab === "insert") {
    groups.append(insertTablesGroup(), insertChartsGroup());
    return;
  }
  if (app === "table" && tab === "formulas") {
    groups.append(...formulasGroups());
    return;
  }
  if (app === "table" && tab === "home") {
    const build = { number: numbersGroup, clipboard: clipboardGroup, font: fontGroup, alignment: alignGroup, styles: stylesGroup, cells: cellsGroup, editing: editingGroup };
    for (const g of RIBBON.table.groups) groups.append(build[g] ? build[g]() : placeholderGroup(g));
    return;
  }
  for (const g of RIBBON[app].groups) {
    const el = document.createElement("div");
    el.className = "group";
    el.innerHTML = `<div class="soon"><i></i><i></i><i></i></div><span class="label">${t(`group.${g}`)}</span>`;
    groups.append(el);
  }
  const hint = document.createElement("span");
  hint.className = "hint";
  hint.textContent = t("editor.soon");
  groups.append(hint);
}

/* ---------- Status bar ---------- */
let statusMessage = null; // {text, error} shown instead of the default status

/** Shows a status message (or the default status when text is null). */
function setStatus(text, error = false) {
  statusMessage = text ? { text, error } : null;
  updateStatus();
}

function updateStatus() {
  const left = $("status-left");
  left.classList.toggle("error", Boolean(statusMessage?.error));
  left.title = statusMessage?.text ?? "";
  if (statusMessage) {
    left.textContent = statusMessage.text;
    return;
  }
  if (app === "scribe") {
    $("status-left").textContent = t("status.ready");
  } else if (app === "slide") {
    $("status-left").textContent = t("status.slide", { n: 1, m: 1 });
  } else {
    $("status-left").textContent = t("status.ready");
  }
}

async function init() {
  const state = await backend.getState();
  app = state.mode.app ?? "scribe";
  installGlobalHandlers(app);
  watchStalls(app);
  log = logger(app);
  document.body.dataset.app = app;
  setLanguage(resolveLanguage(state.settings.language));

  $("app-name").textContent = t(`app.${app}`);
  $("activity-app").textContent = t(`app.${app}`);
  $("app-tile").innerHTML = GLYPHS[app] ?? "";
  const file = state.mode.file;
  $("doc-name").textContent = file ? file.split(/[\\/]/).pop() : t(`editor.untitled.${app}`);
  document.title = `${$("doc-name").textContent} — ${t(`app.${app}`)}`;
  $("status-right").textContent = `Anacleth ${state.version}`;

  if (app === "table") initNumbers(state.locale);
  buildRibbon();
  if (app === "table") {
    await initTable(setStatus, markEdited);
    initSheets(setStatus);
    initCondFmt(setStatus);
    initEdit(setStatus);
    initFormat(setStatus);
    initFormatCells(setStatus, state.locale);
    initSizes(setStatus);
    initStructure(setStatus);
    initEditTools(setStatus);
    initData(setStatus);
    initFormulas(setStatus, state.locale);
    initValidation(setStatus);
    initTables(setStatus);
    initCharts(setStatus);
    initPrint(setStatus);
    await initFiles(setStatus, file);
  }
  if (app === "scribe") await scribe.initScribe(setStatus, file);
  updateStatus();
  log.info("editor ready", { file: state.mode.file, language: state.settings.language });
}

init();
