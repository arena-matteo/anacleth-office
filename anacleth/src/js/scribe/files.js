// Anacleth Scribe documents: new, open, save, save as, recent files and closing with unsaved
// changes (stage 7b; PAG-IO-001/002/003/005/009, XCT-ASV, OQ-027). The core reads and writes
// the files; this module asks the questions and shows the results.
import { backend } from "../bridge.js";
import { ask } from "../dialog.js";
import { t } from "../i18n.js";
import { logger } from "../log.js";
import { getDocJSON, getVersion, loadDoc, markSaved } from "./doc.js";
import { OPAQUE_LABEL } from "./schema.js";

const $ = (id) => document.getElementById(id);
const log = logger("scribe-files");

let doc = { path: null, name: null, format: "docx", dirty: false };
let setStatus = () => {};
let busy = false; // one file dialog or save at a time

function showDocName() {
  const name = doc.name ?? t("editor.untitled.scribe");
  $("doc-name").textContent = doc.dirty ? `${name} •` : name;
  $("doc-name").title = doc.path ?? "";
  document.title = `${name} — ${t("app.scribe")}`;
}

/** The file's name and path (null for a new document): the FILENAME field. */
export const fileInfo = () => (doc.name ? { name: doc.name, path: doc.path } : null);

/** The page changed the document: the band shows the unsaved mark at once. */
export function markEdited() {
  if (doc.dirty) return;
  doc.dirty = true;
  showDocName();
}

/** "2 tabelle, 1 immagine" from the kinds the core kept. */
function keptList(preserved) {
  return Object.entries(preserved)
    .map(([kind, n]) => `${n} ${t(`${OPAQUE_LABEL[kind] ?? "scribe.kept.other"}${n === 1 ? "" : ".n"}`).toLowerCase()}`)
    .join(", ");
}

/* ---------- open ---------- */

async function openHere(path, encoding = null) {
  const name = path.split(/[\\/]/).pop();
  let res;
  try {
    res = await backend.scribeOpen(path, encoding);
  } catch (e) {
    const msg = String(e);
    if (msg.startsWith("UNSUPPORTED:")) setStatus(t("scribe.open.unsupported", { name, ext: msg.slice(12) }), true);
    else setStatus(t("error.open", { name, msg }), true);
    return false;
  }
  if (res.needEncoding !== null && res.needEncoding !== undefined) {
    // Not Unicode: the user says how the text was written (PAG-IO-009 File Conversion)
    const { button, choice } = await ask({
      title: t("scribe.enc.title"),
      text: t("scribe.enc.text", { name, preview: res.needEncoding.slice(0, 160) }),
      choices: [
        { value: "windows-1252", label: t("scribe.enc.windows") },
        { value: "ibm850", label: t("scribe.enc.dos") },
        { value: "utf-8", label: t("scribe.enc.utf8") },
      ],
      buttons: [
        { id: "cancel", label: t("btn.cancel") },
        { id: "ok", label: t("btn.open"), primary: true },
      ],
    });
    log.info(`text encoding: user chose ${button} ${choice}`);
    if (button !== "ok") return false;
    return openHere(path, choice ?? "windows-1252");
  }
  loadDoc(res.content);
  doc = res.doc;
  showDocName();
  const n = res.notes;
  const notes = [n.template ? t("scribe.opened.template", { name }) : t("status.opened", { name })];
  if (res.encoding && res.encoding !== "UTF-8") notes.push(t("scribe.opened.encoding", { enc: res.encoding }));
  const kept = keptList(n.preserved);
  if (kept) notes.push(t("scribe.opened.kept", { list: kept }));
  if (n.macros) notes.push(t("scribe.opened.macros"));
  if (n.signed) notes.push(t("scribe.opened.signed"));
  setStatus(notes.join(" "));
  return true;
}

/** Opens a file: here when this window is still an empty new document, otherwise in a new window. */
export async function openFile(path = null) {
  if (busy) return;
  busy = true;
  try {
    path ??= await backend.pickOpenFile("scribe");
    if (!path) return;
    if (await backend.docIsBlank()) await openHere(path);
    else {
      log.info("opening in a new window", { path });
      await backend.launch("scribe", path);
    }
  } finally {
    busy = false;
  }
}

export function newFile() {
  log.info("new document in a new window");
  backend.launch("scribe").catch((e) => setStatus(String(e), true));
}

/* ---------- save ---------- */

/** Saves (or saves as). Resolves true when the document is on disk. */
export async function save(asNew = false) {
  if (busy) return false;
  busy = true;
  try {
    return await saveInner(asNew, []);
  } finally {
    busy = false;
  }
}

const QUESTIONS = {
  TEXT_ONLY: { title: "scribe.txt.title", text: "scribe.txt.text", ok: "scribe.txt.ok", other: "docx" },
  MACROS: { title: "scribe.macros.title", text: "scribe.macros.text", ok: "scribe.macros.ok", other: "docm" },
  SIGNED: { title: "scribe.signed.title", text: "scribe.signed.text", ok: "btn.save", other: null },
};

async function saveInner(asNew, accept, format = null, chosen = null) {
  let path = chosen;
  if (!path && (asNew || !doc.path)) {
    const fmt = format ?? (doc.format === "txt" && !asNew ? "txt" : ["docx", "docm", "dotx", "txt"].includes(doc.format) ? doc.format : "docx");
    const base = (doc.name ?? `${t("scribe.file.suggested")}.docx`).replace(/\.[^.]+$/, "");
    path = await backend.pickSaveFile(`${base}.${fmt}`, fmt);
    if (!path) return false;
  }
  const version = getVersion();
  let res;
  try {
    res = await backend.scribeSave(path ?? null, getDocJSON(), version, accept);
  } catch (e) {
    const code = String(e);
    if (code === "NEED_PATH") return saveInner(true, accept);
    const q = QUESTIONS[code];
    if (q) {
      const buttons = [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t(q.ok) }];
      if (q.other) buttons.push({ id: "other", label: t("scribe.saveas.fmt", { fmt: `.${q.other}` }), primary: true });
      else buttons[1].primary = true;
      const { button } = await ask({ title: t(q.title), text: t(q.text), buttons });
      log.info(`save question ${code}: user chose ${button}`);
      // The same target again, now agreed; or Save As in the format that keeps everything
      if (button === "ok") return saveInner(false, [...accept, code], null, path);
      if (button === "other") return saveInner(true, accept, q.other);
      return false;
    }
    setStatus(t("error.save", { msg: code }), true);
    return false;
  }
  markSaved();
  doc = res.doc;
  showDocName();
  setStatus(t(res.textOnly ? "scribe.saved.text" : "status.saved", { name: doc.name }));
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
  b.title = t(id === "new" || id === "open" || id === "saveas" ? `scribe.file.${id}.tip` : `file.${id}.tip`);
  b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${ICONS[id]}</svg><span>${t(`file.${id}`)}</span>`;
  b.addEventListener("mousedown", (e) => e.preventDefault());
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
  const items = (await backend.recentFiles().catch(() => [])).filter((r) => r.app === "scribe");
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
  if (document.querySelector(".overlay")) return;
  if (!(e.ctrlKey || e.metaKey) && e.key !== "F12") return;
  if (e.altKey) return;
  let action = null;
  // Save As is F12: Ctrl+Shift+S opens the Apply Styles box in Scribe (PAG-STY-004)
  if (e.key === "F12") action = () => save(true);
  else if (e.code === "KeyS" && !e.shiftKey) action = () => save(false);
  else if (e.code === "KeyO" && !e.shiftKey) action = () => openFile();
  else if (e.code === "KeyN" && !e.shiftKey) action = newFile;
  if (!action) return;
  e.preventDefault();
  e.stopPropagation();
  action();
}

export async function initFiles(statusFn, startFile) {
  setStatus = statusFn;
  document.addEventListener("keydown", onShortcut, true);
  await backend.on("anacleth://close-requested", async () => {
    const { button } = await ask({
      title: t("dlg.unsaved.title"),
      text: t("dlg.unsaved.text", { name: doc.name ?? t("editor.untitled.scribe") }),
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
  // A page restarted after a crash keeps its document (restored by doc.js): open nothing.
  if (startFile && !doc.path && !doc.dirty) await openHere(startFile);
  showDocName();
}
