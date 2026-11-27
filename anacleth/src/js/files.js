// Anacleth Table documents: new, open, save, save as, recent files and closing with unsaved
// changes (milestone 2c; GRD-IO-001..003, XCT-ASV, OQ-027). The core keeps the document
// state; this module asks the questions and shows the results.
import { backend } from "./bridge.js";
import { ask } from "./dialog.js";
import { t } from "./i18n.js";
import { logger } from "./log.js";
import { commitPending, loadSheet } from "./table.js";

const $ = (id) => document.getElementById(id);
const log = logger("files");

let doc = { path: null, name: null, format: "xlsx", dirty: false, lossy: [] };
let setStatus = () => {};
let busy = false; // one file dialog or save at a time

function showDocName() {
  const name = doc.name ?? t("editor.untitled.table");
  $("doc-name").textContent = doc.dirty ? `${name} •` : name;
  $("doc-name").title = doc.path ?? "";
  document.title = `${name} — ${t("app.table")}`;
}

/** The core marks the document as changed; the band mirrors it at once. */
export function markEdited() {
  doc.dirty = true;
  showDocName();
}

function lossyText(codes) {
  return codes
    .map((c) => (c.startsWith("sheets:") ? t("lossy.sheets", { n: c.split(":")[1] }) : t(`lossy.${c}`)))
    .join("; ");
}

/* ---------- open ---------- */

async function openHere(path, sep = null) {
  const name = path.split(/[\\/]/).pop();
  let res;
  try {
    res = await backend.tableOpen(path, sep);
  } catch (e) {
    setStatus(t("error.open", { name, msg: String(e) }), true);
    return false;
  }
  if (res.needSeparator) {
    const labels = { ",": t("sep.comma"), ";": t("sep.semicolon"), "\t": t("sep.tab") };
    const { button, choice } = await ask({
      title: t("dlg.sep.title"),
      text: t("dlg.sep.text", { name }),
      choices: res.needSeparator.map((s) => ({ value: s, label: labels[s] ?? s })),
      buttons: [
        { id: "cancel", label: t("btn.cancel") },
        { id: "ok", label: t("btn.open"), primary: true },
      ],
    });
    if (button !== "ok") return false;
    log.info(`separator chosen by the user: ${JSON.stringify(choice)}`);
    return openHere(path, choice);
  }
  doc = res.doc;
  loadSheet(res.update);
  showDocName();
  const notes = [t("status.opened", { name })];
  if (res.preserved) notes.push(t(res.preserved === 1 ? "status.preserved.one" : "status.preserved", { n: res.preserved }));
  if (doc.lossy.length) notes.push(t("status.lossy", { list: lossyText(doc.lossy) }));
  setStatus(notes.join(" "), doc.lossy.length > 0);
  return true;
}

/** Opens a file: here when this window is still an empty new workbook, otherwise in a new window. */
export async function openFile(path = null) {
  if (busy) return;
  busy = true;
  try {
    path ??= await backend.pickOpenFile("table");
    if (!path) return;
    if (await backend.docIsBlank()) await openHere(path);
    else {
      log.info("opening in a new window", { path });
      await backend.launch("table", path);
    }
  } finally {
    busy = false;
  }
}

export function newFile() {
  log.info("new workbook in a new window");
  backend.launch("table").catch((e) => setStatus(String(e), true));
}

/* ---------- save ---------- */

/** Saves (or saves as). Resolves true when the document is on disk. */
export async function save(asNew = false) {
  if (busy) return false;
  if (!(await commitPending())) return false;
  busy = true;
  try {
    return await saveInner(asNew);
  } finally {
    busy = false;
  }
}

async function saveInner(asNew, allowLossy = false) {
  let path = null;
  if (asNew || !doc.path) {
    const suggested = doc.name ?? `${t("file.suggested")}.xlsx`;
    path = await backend.pickSaveFile(suggested, doc.format);
    if (!path) return false;
  }
  let res;
  try {
    res = await backend.tableSave(path, allowLossy);
  } catch (e) {
    const code = String(e);
    if (code === "NEED_PATH") return saveInner(true);
    if (code === "LOSSY") {
      const { button } = await ask({
        title: t("dlg.lossy.title"),
        text: t("dlg.lossy.text", { list: lossyText(doc.lossy) }),
        buttons: [
          { id: "cancel", label: t("btn.cancel") },
          { id: "overwrite", label: t("btn.overwrite") },
          { id: "saveas", label: t("btn.saveas"), primary: true },
        ],
      });
      log.info(`lossy save: user chose ${button}`);
      if (button === "saveas") return saveInner(true);
      if (button === "overwrite") return saveInner(false, true);
      return false;
    }
    setStatus(t("error.save", { msg: code }), true);
    return false;
  }
  doc = res.doc;
  showDocName();
  setStatus(
    res.activeOnly
      ? t("status.saved.csv.active", { name: doc.name })
      : res.valuesOnly
        ? t("status.saved.csv", { name: doc.name })
        : t("status.saved", { name: doc.name }),
  );
  if (res.authorNotice) {
    await ask({
      title: t("dlg.author.title"),
      text: t("dlg.author.text", { name: res.authorNotice }),
      buttons: [{ id: "ok", label: t("btn.ok"), primary: true }],
    });
  }
  return true;
}

/* ---------- ribbon: File tab ---------- */

const ICONS = {
  new: '<path d="M7 3h7l4 4v14H7z M14 3v4h4" /><path d="M12.5 11v6M9.5 14h6" />',
  open: '<path d="M3 7h6l2 2h10v10H3z" /><path d="M3 11h18" />',
  save: '<path d="M5 4h11l3 3v13H5z" /><path d="M8 4v5h7V4M8 20v-6h8v6" />',
  saveas: '<path d="M5 4h11l3 3v6M5 4v16h7" /><path d="M8 4v5h7V4" /><path d="M14 20l1-3 5-5 2 2-5 5z" />',
};

function commandButton(id, onClick) {
  const b = document.createElement("button");
  b.className = "cmd";
  b.title = t(`file.${id}.tip`);
  b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${ICONS[id]}</svg><span>${t(`file.${id}`)}</span>`;
  b.addEventListener("click", onClick);
  return b;
}

/** Fills the ribbon when the File tab is selected. */
export async function renderFileTab(groups) {
  const cmds = document.createElement("div");
  cmds.className = "group";
  const row = document.createElement("div");
  row.className = "cmds";
  row.append(
    commandButton("new", newFile),
    commandButton("open", () => openFile()),
    commandButton("save", () => save(false)),
    commandButton("saveas", () => save(true)),
  );
  cmds.append(row);
  cmds.insertAdjacentHTML("beforeend", `<span class="label">${t("group.file")}</span>`);

  const recent = document.createElement("div");
  recent.className = "group recent-group";
  const list = document.createElement("div");
  list.className = "recent-list";
  const items = (await backend.recentFiles().catch(() => [])).filter((r) => r.app === "table");
  if (!items.length) list.innerHTML = `<span class="muted small">${t("recent.none")}</span>`;
  for (const item of items.slice(0, 5)) {
    const b = document.createElement("button");
    b.className = "recent-item";
    b.disabled = !item.exists;
    b.title = item.exists ? item.path : `${item.path} — ${t("recent.missing")}`;
    b.textContent = item.name;
    b.addEventListener("click", () => openFile(item.path));
    list.append(b);
  }
  recent.append(list);
  recent.insertAdjacentHTML("beforeend", `<span class="label">${t("group.recent")}</span>`);
  groups.replaceChildren(cmds, recent);
}

/* ---------- setup ---------- */

function onShortcut(e) {
  if (!(e.ctrlKey || e.metaKey) && e.key !== "F12") return;
  const k = e.key.toLowerCase();
  let action = null;
  if (e.key === "F12" || (k === "s" && e.shiftKey)) action = () => save(true);
  else if (k === "s") action = () => save(false);
  else if (k === "o") action = () => openFile();
  else if (k === "n") action = newFile;
  if (!action) return;
  e.preventDefault();
  e.stopPropagation();
  action();
}

export async function initFiles(statusFn, startFile) {
  setStatus = statusFn;
  document.addEventListener("keydown", onShortcut, true);
  await backend.on("anacleth://close-requested", async () => {
    await commitPending();
    const { button } = await ask({
      title: t("dlg.unsaved.title"),
      text: t("dlg.unsaved.text", { name: doc.name ?? t("editor.untitled.table") }),
      buttons: [
        { id: "cancel", label: t("btn.cancel") },
        { id: "discard", label: t("btn.dontsave") },
        { id: "save", label: t("btn.save"), primary: true },
      ],
    });
    log.info(`close with unsaved changes: user chose ${button}`);
    if (button === "discard" || (button === "save" && (await save(false)))) await backend.closeWindow();
  });
  doc = await backend.docInfo();
  if (startFile) await openHere(startFile);
  showDocName();
}
