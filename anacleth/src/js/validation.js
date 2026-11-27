// Anacleth Table: data validation (stage 6d, GRD-DAT-011/012). The Data Validation sheet,
// the drop-down arrow of list cells, the input message, and the alert for entries a rule
// refuses.
import { backend } from "./bridge.js";
import { ask } from "./dialog.js";
import { markEdited } from "./files.js";
import { closePop, popover } from "./format.js";
import { pickButton } from "./formulas.js";
import { t } from "./i18n.js";
import { logger } from "./log.js";
import { el, sheetDialog } from "./sheetdlg.js";
import { applyUpdate, commitPending, onRender, rangeBox, getActive, getRange, isEditing, onDims, onInvalidEntry, onSelectionChange, onUpdate, onZoom } from "./table.js";

const log = logger("validation");
let setStatus = () => {};
const wrap = () => document.querySelector(".grid-wrap");
const focusGrid = () => wrap()?.focus();

let rules = []; // [{ranges, list, prompt}] of the active sheet
let arrow = null;
let note = null;

const ruleAt = (r, c) => rules.find((v) => v.ranges.some(([r1, c1, r2, c2]) => r >= r1 && r <= r2 && c >= c1 && c <= c2)) ?? null;

/* ---------- arrow and input message on the selected cell ---------- */

function place() {
  if (!arrow) return;
  const a = getActive();
  const rule = ruleAt(a.row, a.col);
  // Nothing to show: no layout reads (they cost a full layout of the grid)
  if (!rule) {
    if (!arrow.classList.contains("hidden")) arrow.classList.add("hidden");
    if (!note.classList.contains("hidden")) note.classList.add("hidden");
    return;
  }
  const show = Boolean(rule && !isEditing());
  arrow.classList.toggle("hidden", !(show && rule.list));
  note.classList.toggle("hidden", !(show && rule.prompt));
  if (!show) return;
  const box = rangeBox(a.row, a.col, a.row, a.col);
  const left = box.left + box.width;
  const top = box.top;
  const h = box.height;
  Object.assign(arrow.style, { left: `${left + 1}px`, top: `${top + h - 18}px` });
  if (rule.prompt) {
    note.querySelector(".vn-title").textContent = rule.prompt[0];
    note.querySelector(".vn-text").textContent = rule.prompt[1];
    Object.assign(note.style, { left: `${left - box.width / 2}px`, top: `${top + h + 6}px` });
  }
}

async function openList() {
  if (!(await commitPending())) return;
  const a = getActive();
  const items = await backend.tableValidationList(a.row, a.col).catch(() => []);
  popover(arrow, (pop) => {
    pop.classList.add("vlist-pop");
    if (!items.length) pop.append(el("div", { className: "pal-label", textContent: t("val.list.empty") }));
    for (const item of items) {
      const x = el("button", { className: "menu-item" });
      x.innerHTML = "<span></span>";
      x.firstChild.textContent = item;
      x.addEventListener("click", async () => {
        closePop();
        try {
          applyUpdate(await backend.tableSet(a.row, a.col, item, true));
          markEdited();
        } catch (e) {
          setStatus(String(e), true);
        }
        focusGrid();
      });
      pop.append(x);
    }
    setTimeout(() => pop.querySelector(".menu-item")?.focus());
  });
}

/* ---------- the alert (GRD-DAT-012) ---------- */

async function alertFor(refusal) {
  const text = refusal.text || t("val.alert.default");
  const title = refusal.title || t("app.table");
  log.info(`entry refused by a rule (${refusal.style})`);
  if (refusal.style === "warning") {
    const r = await ask({ title, text: `${text}\n${t("val.alert.continue")}`, buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "no", label: t("val.alert.no") }, { id: "yes", label: t("val.alert.yes"), primary: true }] });
    return r.button === "yes" ? "accept" : r.button === "no" ? "retry" : "cancel";
  }
  if (refusal.style === "information") {
    const r = await ask({ title, text, buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "ok", label: t("btn.ok"), primary: true }] });
    return r.button === "ok" ? "accept" : "cancel";
  }
  const r = await ask({ title, text, buttons: [{ id: "cancel", label: t("btn.cancel") }, { id: "retry", label: t("val.alert.retry"), primary: true }] });
  return r.button === "retry" ? "retry" : "cancel";
}

/* ---------- the Data Validation sheet (GRD-DAT-011) ---------- */

const KINDS = ["any", "whole", "decimal", "list", "date", "time", "textLength", "custom"];
const OPS = ["between", "notBetween", "equal", "notEqual", "greaterThan", "lessThan", "greaterThanOrEqual", "lessThanOrEqual"];

export async function validationDialog() {
  if (!(await commitPending())) return;
  const g = getRange();
  const a = getActive();
  const v = (await backend.tableValidationGet(a.row, a.col).catch(() => null)) ?? { kind: "any", op: "between", f1: "", f2: "", allowBlank: true, dropdown: true, showPrompt: true, promptTitle: "", prompt: "", showError: true, errorStyle: "stop", errorTitle: "", error: "" };
  let handle = null;
  const opt = (value, key) => el("option", { value, textContent: t(key) });
  const kind = el("select", {}, ...KINDS.map((k) => opt(k, `val.kind.${k}`)));
  const op = el("select", {}, ...OPS.map((k) => opt(k, `val.op.${k}`)));
  const f1 = el("input", { type: "text", spellcheck: false });
  const f2 = el("input", { type: "text", spellcheck: false });
  const blank = el("input", { type: "checkbox" });
  const dropdown = el("input", { type: "checkbox" });
  kind.value = v.kind;
  op.value = v.op;
  f1.value = v.f1;
  f2.value = v.f2;
  blank.checked = v.allowBlank;
  dropdown.checked = v.dropdown;
  const label1 = el("span");
  const label2 = el("span");
  const row = (lab, input) => el("label", { className: "nm-field" }, lab, el("span", { className: "fa-field" }, input, pickButton(input, () => handle, { absolute: true, prefix: "=" })));
  const opRow = el("label", { className: "nm-field" }, el("span", { textContent: t("val.data") }), op);
  const r1 = row(label1, f1);
  const r2 = row(label2, f2);
  const dropRow = el("label", { className: "check" }, dropdown, el("span", { textContent: t("val.dropdown") }));
  const hint = el("p", { className: "muted small" });
  const update = () => {
    const k = kind.value;
    const ranged = !["any", "list", "custom"].includes(k);
    const two = ranged && (op.value === "between" || op.value === "notBetween");
    opRow.classList.toggle("hidden", !ranged);
    r1.classList.toggle("hidden", k === "any");
    r2.classList.toggle("hidden", !two);
    dropRow.classList.toggle("hidden", k !== "list");
    const what = k === "date" ? "date" : k === "time" ? "time" : k === "textLength" ? "length" : "value";
    label1.textContent = k === "list" ? t("val.source") : k === "custom" ? t("val.formula") : two ? t(`val.min.${what}`) : t(`val.one.${what}`);
    label2.textContent = t(`val.max.${what}`);
    hint.textContent = k === "list" ? t("val.hint.list") : k === "custom" ? t("val.hint.custom") : k === "any" ? "" : t("val.hint.limits");
  };
  kind.addEventListener("change", update);
  op.addEventListener("change", update);
  update();
  const settings = el(
    "div",
    { className: "val-pane" },
    el("label", { className: "nm-field" }, el("span", { textContent: t("val.allow") }), kind),
    opRow,
    r1,
    r2,
    el("label", { className: "check" }, blank, el("span", { textContent: t("val.blank") })),
    dropRow,
    hint,
  );
  const showPrompt = el("input", { type: "checkbox", checked: v.showPrompt });
  const promptTitle = el("input", { type: "text", value: v.promptTitle });
  const prompt = el("textarea", { rows: 4, value: v.prompt });
  const input = el(
    "div",
    { className: "val-pane hidden" },
    el("label", { className: "check" }, showPrompt, el("span", { textContent: t("val.prompt.show") })),
    el("label", { className: "nm-field" }, el("span", { textContent: t("val.title") }), promptTitle),
    el("label", { className: "nm-field" }, el("span", { textContent: t("val.message") }), prompt),
  );
  const showError = el("input", { type: "checkbox", checked: v.showError });
  const style = el("select", {}, opt("stop", "val.style.stop"), opt("warning", "val.style.warning"), opt("information", "val.style.information"));
  style.value = v.errorStyle;
  const errorTitle = el("input", { type: "text", value: v.errorTitle });
  const error = el("textarea", { rows: 4, value: v.error });
  const alertPane = el(
    "div",
    { className: "val-pane hidden" },
    el("label", { className: "check" }, showError, el("span", { textContent: t("val.error.show") })),
    el("label", { className: "nm-field" }, el("span", { textContent: t("val.style") }), style),
    el("label", { className: "nm-field" }, el("span", { textContent: t("val.title") }), errorTitle),
    el("label", { className: "nm-field" }, el("span", { textContent: t("val.message") }), error),
  );
  const panes = [settings, input, alertPane];
  const tabs = el("div", { className: "fc-tabs" });
  ["val.tab.settings", "val.tab.input", "val.tab.error"].forEach((k, i) => {
    const b = el("button", { className: "fc-tab", type: "button", textContent: t(k) });
    b.setAttribute("aria-selected", String(i === 0));
    b.addEventListener("click", () => {
      tabs.querySelectorAll(".fc-tab").forEach((x, j) => x.setAttribute("aria-selected", String(i === j)));
      panes.forEach((p, j) => p.classList.toggle("hidden", i !== j));
    });
    tabs.append(b);
  });
  const err = el("p", { className: "error small" });
  const body = el("div", { className: "val-body" }, tabs, ...panes, err);
  const send = (h, rule) =>
    backend
      .tableValidationSet(g, rule)
      .then((u) => {
        applyUpdate(u);
        markEdited();
        setStatus(rule ? t("val.saved") : t("val.cleared"));
        h.done("ok");
      })
      .catch((e) => {
        const code = String(e);
        const msg = t(`val.err.${code}`);
        err.textContent = msg === `val.err.${code}` ? code : msg;
      });
  await sheetDialog({
    title: t("val.title.dialog"),
    body,
    cls: "val-dialog",
    onOpen: (h) => (handle = h),
    buttons: [
      { id: "clear", label: t("val.clearall"), left: true, keep: true, onClick: (h) => send(h, null) },
      { id: "cancel", label: t("btn.cancel") },
      {
        id: "ok",
        label: t("btn.ok"),
        primary: true,
        keep: true,
        onClick: (h) =>
          send(h, {
            kind: kind.value,
            op: op.value,
            f1: f1.value,
            f2: f2.value,
            allowBlank: blank.checked,
            dropdown: dropdown.checked,
            showPrompt: showPrompt.checked,
            promptTitle: promptTitle.value,
            prompt: prompt.value,
            showError: showError.checked,
            errorStyle: style.value,
            errorTitle: errorTitle.value,
            error: error.value,
          }),
      },
    ],
  });
  focusGrid();
}

/* ---------- ribbon ---------- */

/** Data › Data Tools. */
export function dataToolsGroup() {
  const b = el("button", { className: "cmd" });
  b.innerHTML = '<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3.5" y="4" width="11" height="16" rx="1.5"/><path d="M6.5 8.5h5M6.5 12h5M6.5 15.5h3"/><path d="m14 15 2.5 2.5L21 12"/></svg><span></span>';
  b.querySelector("span").textContent = t("val.cmd");
  b.title = t("val.cmd");
  b.addEventListener("mousedown", (e) => e.preventDefault());
  b.addEventListener("click", validationDialog);
  const g = el("div", { className: "group" });
  g.append(el("div", { className: "cmds" }, b), el("span", { className: "label", textContent: t("group.datatools") }));
  return g;
}

/* ---------- setup ---------- */

function onKey(e) {
  if (e.altKey && !e.ctrlKey && e.key === "ArrowDown" && !isEditing() && !document.querySelector(".overlay") && arrow && !arrow.classList.contains("hidden")) {
    e.preventDefault();
    e.stopImmediatePropagation();
    openList();
  }
}

export function initValidation(statusFn) {
  setStatus = statusFn;
  arrow = el("button", { className: "vlist-btn hidden", type: "button", title: t("val.list.tip") });
  arrow.innerHTML = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4"/></svg>';
  arrow.addEventListener("mousedown", (e) => {
    e.preventDefault();
    e.stopPropagation();
  });
  arrow.addEventListener("click", openList);
  note = el("div", { className: "vnote hidden", role: "note" }, el("div", { className: "vn-title" }), el("div", { className: "vn-text" }));
  wrap().append(arrow, note);
  onUpdate((u) => {
    if ("validations" in u) rules = u.validations ?? [];
    place();
  });
  onSelectionChange(place);
  onRender(place);
  onDims(place);
  onZoom(place);
  document.addEventListener("focusin", place);
  window.addEventListener("resize", place);
  document.addEventListener("keydown", onKey, true);
  onInvalidEntry(alertFor);
}
