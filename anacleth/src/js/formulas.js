// Anacleth Table: the Formulas tab (stage 6d). Insert Function and Function Arguments
// (GRD-FX-044), defined names: Define Name, Name Manager, Use in Formula, Create from
// Selection (GRD-FX-014/015), and the cell picker the dialogs share.
import { backend } from "./bridge.js";
import { markEdited } from "./files.js";
import { CATEGORIES, FUNCTIONS } from "./fnmeta.js";
import { closePop, popover } from "./format.js";
import { language, t } from "./i18n.js";
import { logger } from "./log.js";
import { el, sheetDialog } from "./sheetdlg.js";
import { activate } from "./sheets.js";
import { applyUpdate, cellView, colName, entryText, getRange, getSheets, insertIntoEntry, isEditing, onSelectionEnd, selectRange, setPickMode } from "./table.js";

const log = logger("formulas");
let setStatus = () => {};
let argSep = ",";
const wrap = () => document.querySelector(".grid-wrap");
const focusGrid = () => wrap()?.focus();

function message(code, prefix) {
  const msg = t(`${prefix}.${code}`);
  setStatus(msg === `${prefix}.${code}` ? String(code) : msg, true);
}

const lang = () => (language() === "it" ? "it" : "en");

/* ---------- cell picker: the sheet steps aside while cells are chosen ---------- */

let picking = null; // {handle, input, absolute, sheetName}

const plainSheet = (n) => /^[\p{L}_][\p{L}\p{N}_.]*$/u.test(n) && !/^[A-Za-z]{1,3}\d+$/.test(n) && !/^[RrCc]\d*$/.test(n);
export const quoteSheet = (n) => (plainSheet(n) ? n : `'${n.replace(/'/g, "''")}'`);
const activeSheetName = () => {
  const { sheets, active } = getSheets();
  return sheets.find((s) => s.id === active)?.name ?? "";
};

/** "A1:B3" (or "$A$1:$B$3"), with the sheet when asked. */
export function rangeText(g, { absolute = false, sheet = false } = {}) {
  const a = (r, c) => (absolute ? `$${colName(c)}$${r + 1}` : `${colName(c)}${r + 1}`);
  const ref = g.r1 === g.r2 && g.c1 === g.c2 ? a(g.r1, g.c1) : `${a(g.r1, g.c1)}:${a(g.r2, g.c2)}`;
  return sheet ? `${quoteSheet(activeSheetName())}!${ref}` : ref;
}

/** A small button beside a field that lets the user select cells on the sheet. */
export function pickButton(input, handle, opts = {}) {
  const b = el("button", { className: "pick-btn", type: "button", title: t("pick.tip") });
  b.innerHTML = '<svg viewBox="0 0 16 16" aria-hidden="true"><rect x="2" y="2.5" width="12" height="11" rx="1.5"/><path d="M2 6.5h12M6 2.5v11"/><rect x="6" y="6.5" width="4" height="3.5" fill="currentColor" stroke="none"/></svg>';
  b.addEventListener("click", () => {
    picking = { handle: handle(), input, ...opts };
    picking.handle.hide();
    setPickMode(true);
    setStatus(t("pick.status"));
    focusGrid();
  });
  return b;
}

function finishPick(g) {
  if (!picking) return;
  const opts = picking;
  const { handle, input, prefix = "" } = opts;
  picking = null;
  setPickMode(false);
  if (g) {
    const text = prefix + rangeText(g, opts);
    input.value = text;
    input.dispatchEvent(new Event("input", { bubbles: true }));
  }
  setStatus(null);
  handle.show();
  input.focus();
}

/* ---------- Insert Function (GRD-FX-044) ---------- */

let recent = [];
try {
  recent = JSON.parse(localStorage.getItem("anacleth.recentFunctions") ?? "[]");
} catch {
  recent = [];
}

function remember(name) {
  recent = [name, ...recent.filter((x) => x !== name)].slice(0, 10);
  try {
    localStorage.setItem("anacleth.recentFunctions", JSON.stringify(recent));
  } catch {
    /* private storage: not kept */
  }
}

const syntax = (name) => {
  const f = FUNCTIONS[name];
  const l = lang();
  const parts = f.args.map((a) => (a.rep ? `[${a[l]}]${argSep}…` : a.opt ? `[${a[l]}]` : a[l]));
  return `${name}(${parts.join(argSep)})`;
};

export async function insertFunction() {
  const typed = entryText();
  const search = el("input", { type: "search", placeholder: t("fx.search") });
  const cat = el("select", {}, el("option", { value: "recent", textContent: t("fx.cat.recent") }), el("option", { value: "all", textContent: t("fx.cat.all") }), ...CATEGORIES.map((c) => el("option", { value: c, textContent: t(`fx.cat.${c}`) })));
  cat.value = recent.length ? "recent" : "all";
  const list = el("div", { className: "fx-list", tabIndex: 0 });
  const syn = el("div", { className: "fx-syntax" });
  const desc = el("p", { className: "fx-desc muted" });
  let chosen = null;
  const choose = (name) => {
    chosen = name;
    list.querySelectorAll(".fx-item").forEach((x) => x.setAttribute("aria-selected", String(x.dataset.name === name)));
    syn.textContent = name ? syntax(name) : "";
    desc.textContent = name ? FUNCTIONS[name][lang()] : "";
  };
  const fill = () => {
    const q = search.value.trim().toLowerCase();
    let names = Object.keys(FUNCTIONS).sort();
    if (q) names = names.filter((n) => n.toLowerCase().includes(q) || FUNCTIONS[n][lang()].toLowerCase().includes(q));
    else if (cat.value === "recent") names = recent.filter((n) => FUNCTIONS[n]);
    else if (cat.value !== "all") names = names.filter((n) => FUNCTIONS[n].cat === cat.value);
    list.replaceChildren(
      ...names.map((n) => {
        const x = el("button", { className: "fx-item", type: "button", textContent: n });
        x.dataset.name = n;
        x.addEventListener("click", () => choose(n));
        x.addEventListener("dblclick", () => handle?.done("ok"));
        return x;
      }),
    );
    choose(names[0] ?? null);
  };
  let handle = null;
  search.addEventListener("input", fill);
  cat.addEventListener("change", fill);
  list.addEventListener("keydown", (e) => {
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    e.preventDefault();
    const items = [...list.querySelectorAll(".fx-item")];
    const i = items.findIndex((x) => x.dataset.name === chosen) + (e.key === "ArrowDown" ? 1 : -1);
    if (items[i]) {
      choose(items[i].dataset.name);
      items[i].scrollIntoView({ block: "nearest" });
    }
  });
  const body = el(
    "div",
    { className: "fx-body" },
    el("label", { textContent: t("fx.searchlabel") }),
    search,
    el("label", { textContent: t("fx.category") }),
    cat,
    el("label", { textContent: t("fx.pick") }),
    list,
    syn,
    desc,
  );
  fill();
  const r = await sheetDialog({ title: t("fx.title"), body, cls: "fx-dialog", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }], onOpen: (h) => (handle = h) });
  if (r !== "ok" || !chosen) return focusGrid();
  remember(chosen);
  log.info(`insert function ${chosen}`);
  return functionArguments(chosen, typed);
}

/** The Function Arguments sheet: one box per argument, values and result as you type. */
async function functionArguments(name, typedBefore) {
  const f = FUNCTIONS[name];
  const l = lang();
  const rows = el("div", { className: "fa-rows" });
  const argDesc = el("p", { className: "fa-argdesc" });
  const result = el("div", { className: "fa-result" });
  const boxes = [];
  let handle = null;
  let timer = null;
  const build = () => {
    const parts = boxes.map((b) => b.input.value.trim());
    while (parts.length && !parts[parts.length - 1]) parts.pop();
    return `${name}(${parts.join(argSep)})`;
  };
  const refresh = () => {
    clearTimeout(timer);
    timer = setTimeout(async () => {
      for (const b of boxes) {
        const v = b.input.value.trim();
        b.value.textContent = v ? `= ${await backend.tableEval(v).catch(() => t("fa.bad"))}` : "";
      }
      const value = await backend.tableEval(build()).catch(() => "");
      result.textContent = value ? `${t("fa.result")} = ${value}` : `${t("fa.result")} =`;
    }, 150);
  };
  const addBox = (spec, n) => {
    const label = spec.rep ? `${spec[l].replace(/\d+$/, "")}${n}` : spec[l];
    const input = el("input", { type: "text", spellcheck: false });
    const value = el("span", { className: "fa-value" });
    const lab = el("span", { className: `fa-label${spec.opt ? "" : " req"}`, textContent: label });
    const row = el("div", { className: "fa-row" }, lab, el("span", { className: "fa-field" }, input, pickButton(input, () => handle)), value);
    rows.append(row);
    const box = { spec, input, value };
    boxes.push(box);
    input.addEventListener("focus", () => (argDesc.textContent = `${label}: ${spec[`d${l}`]}`));
    input.addEventListener("input", () => {
      // Repeating arguments: a new box appears when the last one is filled
      if (spec.rep && box === boxes[boxes.length - 1] && input.value.trim() && boxes.length < 30) addBox(spec, n + 1);
      refresh();
    });
  };
  f.args.forEach((spec, i) => addBox(spec, spec.rep ? i + 1 : i + 1));
  if (!f.args.length) rows.append(el("p", { className: "muted", textContent: t("fa.noargs") }));
  // A selected range starts the first argument of SUM and the like, as in the reference
  const g = getRange();
  if (boxes[0] && !isEditing() && (g.r1 !== g.r2 || g.c1 !== g.c2) && ["math", "stat"].includes(f.cat)) {
    boxes[0].input.value = rangeText(g);
  }
  const body = el("div", { className: "fa-body" }, el("div", { className: "fa-name", textContent: name }), rows, el("p", { className: "fa-fdesc", textContent: f[l] }), argDesc, result);
  refresh();
  const r = await sheetDialog({ title: t("fa.title"), body, cls: "fa-dialog", buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }], onOpen: (h) => (handle = h) });
  if (r !== "ok") return focusGrid();
  const text = build();
  log.info(`function entered: ${text}`);
  // Typing a formula already: the call goes in at the caret; otherwise the cell gets it now
  await insertIntoEntry(text, typedBefore == null);
}

/* ---------- defined names (GRD-FX-014/015) ---------- */

const scopeLabel = (scope) => (scope == null ? t("names.workbook") : getSheets().sheets.find((s) => s.id === scope)?.name ?? "?");

/** The Define Name / Edit Name sheet. Resolves true when a name was saved. */
async function nameDialog(existing = null) {
  const name = el("input", { type: "text", value: existing?.name ?? "", spellcheck: false });
  const scope = el("select", {}, el("option", { value: "", textContent: t("names.workbook") }), ...getSheets().sheets.map((s) => el("option", { value: String(s.id), textContent: s.name })));
  scope.value = existing?.scope == null ? "" : String(existing.scope);
  scope.disabled = Boolean(existing);
  const comment = el("textarea", { rows: 3, value: existing?.comment ?? "" });
  const refers = el("input", { type: "text", value: existing?.refers ?? `=${rangeText(getRange(), { absolute: true, sheet: true })}`, spellcheck: false });
  let handle = null;
  const err = el("p", { className: "error small" });
  const field = (label, x) => el("label", { className: "nm-field" }, el("span", { textContent: label }), x);
  const body = el(
    "div",
    { className: "nm-body" },
    field(t("names.name"), name),
    field(t("names.scope"), scope),
    field(t("names.comment"), comment),
    field(t("names.refers"), el("span", { className: "fa-field" }, refers, pickButton(refers, () => handle, { absolute: true, sheet: true, prefix: "=" }))),
    err,
  );
  // Suggest a name from the label next to the selection
  if (!existing) {
    const g = getRange();
    const left = g.c1 > 0 ? cellView(g.r1, g.c1 - 1)?.display : "";
    const above = g.r1 > 0 ? cellView(g.r1 - 1, g.c1)?.display : "";
    const label = (g.r1 === g.r2 ? left : above) || left || above || "";
    name.value = label.trim().replace(/[^\p{L}\p{N}_.]+/gu, "_").replace(/^(\d)/, "_$1");
  }
  let saved = false;
  await sheetDialog({
    title: t(existing ? "names.edit.title" : "names.new.title"),
    body,
    cls: "nm-dialog",
    onOpen: (h) => (handle = h),
    buttons: [
      { id: "cancel", label: t("btn.cancel") },
      {
        id: "ok",
        label: t("btn.ok"),
        primary: true,
        keep: true,
        onClick: (h) => {
          const old = existing ? [existing.name, existing.scope] : null;
          backend
            .tableNameSet(old, name.value, scope.value ? Number(scope.value) : null, refers.value, comment.value)
            .then((u) => {
              applyUpdate(u);
              markEdited();
              saved = true;
              h.done("ok");
            })
            .catch((e) => {
              const code = String(e);
              const msg = t(`names.err.${code}`);
              err.textContent = msg === `names.err.${code}` ? code : msg;
            });
        },
      },
    ],
  });
  return saved;
}

export async function defineName() {
  if (await nameDialog()) setStatus(t("names.saved"));
  focusGrid();
}

export async function nameManager() {
  let names = await backend.tableNames();
  let selected = null;
  const list = el("div", { className: "nm-list" });
  const render = () => {
    const head = el("div", { className: "nm-row head" }, ...["names.name", "names.value", "names.refers", "names.scope", "names.comment"].map((k) => el("span", { textContent: t(k) })));
    const rows = names.map((n) => {
      const row = el("button", { className: "nm-row", type: "button" }, el("span", { textContent: n.name }), el("span", { textContent: n.value }), el("span", { textContent: n.refers }), el("span", { textContent: scopeLabel(n.scope) }), el("span", { textContent: n.comment ?? "" }));
      row.setAttribute("aria-selected", String(selected === n));
      row.addEventListener("click", () => {
        selected = n;
        render();
      });
      row.addEventListener("dblclick", () => edit());
      return row;
    });
    list.replaceChildren(head, ...rows);
    if (!names.length) list.append(el("p", { className: "muted nm-empty", textContent: t("names.none") }));
    editBtn.disabled = delBtn.disabled = !selected;
  };
  const reload = async () => {
    names = await backend.tableNames();
    selected = names.find((n) => selected && n.name === selected.name && n.scope === selected.scope) ?? null;
    render();
  };
  const tools = el("div", { className: "cf-tools" });
  const newBtn = el("button", { textContent: t("names.new") });
  const editBtn = el("button", { textContent: t("names.editbtn") });
  const delBtn = el("button", { textContent: t("names.delete") });
  const edit = async () => {
    if (selected && (await nameDialog(selected))) reload();
  };
  newBtn.addEventListener("click", async () => {
    if (await nameDialog()) reload();
  });
  editBtn.addEventListener("click", edit);
  delBtn.addEventListener("click", async () => {
    if (!selected) return;
    try {
      applyUpdate(await backend.tableNameDelete(selected.name, selected.scope));
      markEdited();
      selected = null;
      reload();
    } catch (e) {
      setStatus(String(e), true);
    }
  });
  tools.append(newBtn, editBtn, delBtn);
  const body = el("div", { className: "nm-body" }, tools, list);
  render();
  await sheetDialog({ title: t("names.manager"), body, cls: "nm-manager", buttons: [{ id: "close", label: t("btn.close"), primary: true }] });
  focusGrid();
}

/** Use in Formula: the names, to put in the entry being typed. */
async function useInFormula(anchor) {
  const names = await backend.tableNames();
  popover(anchor, (pop) => {
    pop.classList.add("border-pop");
    if (!names.length) pop.append(el("div", { className: "pal-label", textContent: t("names.none") }));
    for (const n of names) {
      const x = el("button", { className: "menu-item" });
      x.innerHTML = "<span></span><kbd></kbd>";
      x.firstChild.textContent = n.name;
      x.lastChild.textContent = n.refers;
      x.addEventListener("click", () => {
        closePop();
        insertIntoEntry(n.name);
      });
      pop.append(x);
    }
  });
}

async function createFromSelection() {
  const g = getRange();
  const box = (key, on) => el("label", { className: "check" }, el("input", { type: "checkbox", checked: on }), el("span", { textContent: t(key) }));
  const top = box("names.from.top", g.r2 > g.r1);
  const left = box("names.from.left", g.c2 > g.c1 && g.r2 === g.r1);
  const bottom = box("names.from.bottom", false);
  const right = box("names.from.right", false);
  const body = el("div", { className: "nm-body" }, el("p", { textContent: t("names.from.text") }), top, left, bottom, right);
  const r = await sheetDialog({ title: t("names.from.title"), body, buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
  if (r !== "ok") return focusGrid();
  const on = (x) => x.firstChild.checked;
  try {
    const made = await backend.tableNamesFromSelection(g, on(top), on(left), on(bottom), on(right));
    if (made.length) markEdited();
    setStatus(made.length ? t("names.from.done", { n: made.length, list: made.join(", ") }) : t("names.from.none"), !made.length);
  } catch (e) {
    setStatus(String(e), true);
  }
  focusGrid();
}

/* ---------- ribbon ---------- */

const ICONS = {
  fx: '<path d="M14 4h-2.5a2 2 0 0 0-2 1.8L8 19.5a2 2 0 0 1-2 1.5H5M7 11h7"/><path d="m15 12 5 6m0-6-5 6"/>',
  manager: '<rect x="3.5" y="4" width="17" height="16" rx="2"/><path d="M7 9h10M7 13h10M7 17h6"/>',
  define: '<path d="M4 17V7h4l2 3h10v7z"/><path d="M14 13h4M16 11v4"/>',
  use: '<path d="M5 6h14M5 12h9M5 18h6"/><path d="m16 15 3 3-3 3"/>',
  create: '<rect x="3.5" y="4" width="17" height="16" rx="2"/><path d="M3.5 9h17M9 4v16"/>',
};

function cmd(icon, label, fn, small = false) {
  const b = el("button", { className: small ? "cmd small" : "cmd" });
  b.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${ICONS[icon]}</svg><span></span>`;
  b.querySelector("span").textContent = label;
  b.addEventListener("mousedown", (e) => e.preventDefault());
  b.addEventListener("click", (e) => fn(e.currentTarget));
  return b;
}

function group(label, ...kids) {
  const g = el("div", { className: "group" });
  g.append(el("div", { className: "cmds" }, ...kids));
  g.append(el("span", { className: "label", textContent: label }));
  return g;
}

/** Formulas › Function Library and Defined Names. */
export function formulasGroups() {
  return [
    group(t("group.functions"), cmd("fx", t("fx.cmd"), insertFunction)),
    group(
      t("group.names"),
      cmd("manager", t("names.manager"), nameManager),
      el("div", { className: "stack" }, cmd("define", t("names.define"), defineName, true), cmd("use", t("names.use"), (b) => useInFormula(b), true), cmd("create", t("names.from.cmd"), createFromSelection, true)),
    ),
  ];
}

/* ---------- keys ---------- */

function onKey(e) {
  if (picking) {
    if (e.key === "Escape" || e.key === "Enter") {
      e.preventDefault();
      e.stopPropagation();
      finishPick(e.key === "Enter" ? getRange() : null);
    }
    return;
  }
  if (document.querySelector(".overlay")) return;
  if (e.key !== "F3" || e.altKey || e.metaKey) return;
  let action = null;
  if (e.shiftKey && !e.ctrlKey) action = insertFunction;
  else if (e.ctrlKey && !e.shiftKey && !isEditing()) action = nameManager;
  else if (e.ctrlKey && e.shiftKey && !isEditing()) action = createFromSelection;
  else if (!e.ctrlKey && !e.shiftKey && isEditing()) action = () => useInFormula(document.querySelector(".cell-editor") ?? document.getElementById("formula"));
  if (!action) return;
  e.preventDefault();
  e.stopPropagation();
  action();
}

export function initFormulas(statusFn, localeCode) {
  setStatus = statusFn;
  argSep = localeCode === "it" ? ";" : ",";
  document.addEventListener("keydown", onKey, true);
  onSelectionEnd((g) => {
    if (picking) finishPick(g);
  });
  // The Name Box arrow lists the names; picking one goes there
  const arrow = document.getElementById("name-arrow");
  arrow?.addEventListener("mousedown", (e) => e.preventDefault());
  arrow?.addEventListener("click", async () => {
    const names = await backend.tableNames().catch(() => []);
    popover(arrow, (pop) => {
      pop.classList.add("border-pop");
      if (!names.length) pop.append(el("div", { className: "pal-label", textContent: t("names.none") }));
      for (const n of names) {
        const x = el("button", { className: "menu-item" });
        x.innerHTML = "<span></span><kbd></kbd>";
        x.firstChild.textContent = n.name;
        x.lastChild.textContent = n.refers;
        x.addEventListener("click", async () => {
          closePop();
          try {
            const r = await backend.tableGoto(n.name);
            if (r.sheet !== getSheets().active) await activate(r.sheet);
            selectRange(...r.range);
            setStatus(null);
          } catch {
            setStatus(t("names.notrange", { name: n.name }));
          }
          focusGrid();
        });
        pop.append(x);
      }
    });
  });
  if (arrow) arrow.title = t("names.box.tip");
  const fx = document.getElementById("fx-btn");
  fx?.addEventListener("mousedown", (e) => e.preventDefault());
  fx?.addEventListener("click", insertFunction);
  if (fx) fx.title = `${t("fx.cmd")} (Maiusc+F3)`.replace("Maiusc", language() === "it" ? "Maiusc" : "Shift");
}
