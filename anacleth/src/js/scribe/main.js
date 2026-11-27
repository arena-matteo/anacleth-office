// Anacleth Scribe: start-up of the word processor window (stage 7a: text core).
import { t } from "../i18n.js";
import { initDoc, onChange, setNotice, setOpeners, stats } from "./doc.js";
import { initDialogs } from "./dialogs.js";
import { initFiles, markEdited, renderFileTab as fileTab } from "./files.js";
import { initHeaderFooter } from "./hf.js";
import { initLayout, setMode } from "./layout.js";
import { initPageSetup, insertGroups, layoutGroups, viewGroups } from "./pagesetup.js";
import { exportPdf, initPrint, openPrintView } from "./print.js";
import { clipboardGroup, fontGroup, initHome, paragraphGroup } from "./home.js";
import { initStylesUi, stylesGroup } from "./stylesui.js";
import { initTableUi, insertTableGroup } from "./tableui.js";
import { initImageUi, insertPicturesGroup } from "./imageui.js";
import { editingGroup, initRefsUi, linksGroup, notesGroup, showGroup, textGroup, tocGroup } from "./refsui.js";

export { clipboardGroup, editingGroup, fontGroup, paragraphGroup, stylesGroup };

/** The File tab: files and recent documents, then Print and Export PDF. */
export async function renderFileTab(groups) {
  await fileTab(groups);
  const g = document.createElement("div");
  g.className = "group";
  const cmds = document.createElement("div");
  cmds.className = "cmds";
  const cmd = (icon, label, tip, fn) => {
    const b = document.createElement("button");
    b.className = "cmd";
    b.title = tip;
    b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${icon}</svg><span></span>`;
    b.querySelector("span").textContent = label;
    b.addEventListener("mousedown", (e) => e.preventDefault());
    b.addEventListener("click", fn);
    return b;
  };
  cmds.append(
    cmd('<rect x="6" y="3" width="12" height="6"/><rect x="3" y="9" width="18" height="8" rx="1.5"/><rect x="7" y="14" width="10" height="7"/>', t("print.title"), `${t("print.title")} (Ctrl+P)`, () => openPrintView()),
    cmd('<path d="M7 3h7l4 4v14H7z M14 3v4h4"/><path d="M9.5 16v-4h1.5a1.2 1.2 0 0 1 0 2.4H9.5"/>', t("print.pdf"), t("print.pdf"), () => exportPdf()),
  );
  g.append(cmds);
  g.insertAdjacentHTML("beforeend", `<span class="label">${t("group.print")}</span>`);
  groups.append(g);
}

/** Groups of the Layout, Insert and View tabs. */
export function tabGroups(tab) {
  if (tab === "layout") return layoutGroups();
  if (tab === "references") return [tocGroup(), notesGroup()];
  if (tab === "insert") {
    const [pages, ...rest] = insertGroups();
    return [pages, insertTableGroup(), insertPicturesGroup(), linksGroup(), ...rest, textGroup()];
  }
  const [views, ...rest] = viewGroups();
  return [views, showGroup(), ...rest];
}

/** Words and characters in the status bar (of the selection when there is one). */
function showStats() {
  const s = stats();
  const el = document.getElementById("status-stats");
  const count = (key, n) => t(n === 1 ? `${key}.one` : key, { n: n.toLocaleString() });
  el.textContent = t(s.selection ? "scribe.stats.sel" : "scribe.stats", { words: count("scribe.words", s.words), chars: count("scribe.chars", s.chars) });
}

export async function initScribe(setStatus, startFile = null) {
  const page = document.getElementById("scribe-page");
  const desk = document.querySelector(".view[data-view=scribe] .desk");
  initLayout(desk, document.getElementById("scribe-pages"), document.getElementById("scribe-sheets"), page);
  await initDoc(page, markEdited);
  initPageSetup();
  initHeaderFooter();
  initPrint(setStatus);
  setOpeners({ print: openPrintView, printLayout: () => setMode("print"), draft: () => setMode("draft") });
  setNotice((msg) => setStatus(msg));
  initHome();
  initDialogs();
  initStylesUi();
  initTableUi();
  initImageUi(setStatus);
  initRefsUi(setStatus);
  let timer = 0;
  onChange((_state, docChanged) => {
    if (docChanged) setStatus(null);
    clearTimeout(timer);
    timer = setTimeout(showStats, 150);
  });
  showStats();
  await initFiles(setStatus, startFile);
  // A click on the grey desk around the page puts the cursor in the text.
  desk.addEventListener("mousedown", (e) => {
    if (document.querySelector(".pages.hf-editing")) return; // hf.js decides
    if (e.target.classList.contains("desk") || e.target.classList.contains("pages") || e.target.classList.contains("pages-frame") || e.target.classList.contains("sheets") || (e.target.classList.contains("sheet") && !document.querySelector(".pages.hf-editing"))) {
      e.preventDefault();
      page.querySelector(".ProseMirror")?.focus();
    }
  });
}
