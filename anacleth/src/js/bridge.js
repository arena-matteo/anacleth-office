// Thin wrapper around the Tauri backend commands (see src-tauri/src/lib.rs).
// Every call is traced, and failures are logged as errors.
import { logger } from "./log.js";

const log = logger("bridge");

// Commands whose failures are normal user feedback (logged by the core at info level).
const EXPECTED_FAILURES = new Set(["scribe_open", "scribe_save", "table_cf_set", "table_cf_clear", "table_sheet", "table_set", "table_save", "table_undo", "table_paste", "table_paste_special", "table_painter_apply", "table_merge", "table_unmerge", "table_format_cells", "table_structure", "table_fill", "table_goto", "table_sort", "table_filter", "table_filter_set", "table_filter_list", "table_name_set", "table_name_delete", "table_eval", "table_validation_set", "table_table_create", "table_table_set", "table_table_resize", "table_chart_source", "table_chart_set", "table_print_area", "table_print_titles", "print_pages"]);

// A call slower than this is logged (diagnosing sluggishness).
const SLOW_CALL_MS = 100;

async function invoke(cmd, args) {
  log.trace(`call ${cmd}`);
  const started = performance.now();
  try {
    return await window.__TAURI__.core.invoke(cmd, args);
  } catch (e) {
    if (!EXPECTED_FAILURES.has(cmd)) log.error(`command ${cmd} failed: ${e}`);
    throw e;
  } finally {
    const ms = Math.round(performance.now() - started);
    if (ms > SLOW_CALL_MS) log.info(`slow call ${cmd}: ${ms} ms`);
  }
}

export const backend = {
  getState: () => invoke("get_state"),
  pickFolder: () => invoke("pick_folder"),
  setDataDir: (path) => invoke("set_data_dir", { path }),
  saveSettings: (settings) => invoke("save_settings", { settings }),
  launch: (app, file = null) => invoke("launch", { app, file }),
  openLogFolder: () => invoke("open_log_folder"),
  scribeSync: (doc, version) => invoke("scribe_sync", { doc, version }),
  scribeOpen: (path, encoding = null) => invoke("scribe_open", { path, encoding }),
  scribeSave: (path, content, version, accept) => invoke("scribe_save", { path, content, version, accept }),
  scribeRestore: () => invoke("scribe_restore"),
  tableSet: (row, col, input, force = false) => invoke("table_set", { row, col, input, force }),
  tableCells: () => invoke("table_cells"),
  tableFunctions: () => invoke("table_functions"),
  tableFormat: (g, code) => invoke("table_format", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, code }),
  tableStyle: (g, patch) => invoke("table_style", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, patch }),
  tableBorder: (g, preset, line, color) => invoke("table_border", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, preset, line, color }),
  tableSize: (what, g, size) => invoke("table_size", { what, r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, size }),
  tableHide: (cols, hidden, g) => invoke("table_hide", { cols, hidden, r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2 }),
  tableStyleOf: (row, col) => invoke("table_style_of", { row, col }),
  tableDecimals: (g, row, col, delta) => invoke("table_decimals", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, row, col, delta }),
  tableClear: (r1, c1, r2, c2) => invoke("table_clear", { r1, c1, r2, c2 }),
  tableStats: (r1, c1, r2, c2) => invoke("table_stats", { r1, c1, r2, c2 }),
  tableUndo: (redo) => invoke("table_undo", { redo }),
  tableCopy: (g, cut) => invoke("table_copy", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, cut }),
  tablePaste: (g, confirmLarge) => invoke("table_paste", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, confirmLarge }),
  tableClipCancel: () => invoke("table_clip_cancel"),
  tablePasteSpecial: (g, options, confirmLarge) =>
    invoke("table_paste_special", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, options, confirmLarge }),
  tablePainterPick: (g) => invoke("table_painter_pick", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2 }),
  tableFill: (src, target, mode) => invoke("table_fill", { src, target, mode }),
  tableClearParts: (g, what) => invoke("table_clear_parts", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, what }),
  tableZoom: (percent) => invoke("table_zoom", { percent }),
  /** Go To / Name Box; `define` = the selection to name when the text is a new name */
  tableGoto: (text, define = null) => invoke("table_goto", { text, define }),
  tableNames: () => invoke("table_names"),
  tableNameSet: (old, name, scope, refers, comment) => invoke("table_name_set", { old, name, scope, refers, comment }),
  tableNameDelete: (name, scope) => invoke("table_name_delete", { name, scope }),
  tableNamesFromSelection: (g, top, left, bottom, right) => invoke("table_names_from_selection", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, top, left, bottom, right }),
  tableEval: (formula) => invoke("table_eval", { formula }),
  tableValidationGet: (row, col) => invoke("table_validation_get", { row, col }),
  tableValidationSet: (g, rule) => invoke("table_validation_set", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, rule }),
  tableValidationList: (row, col) => invoke("table_validation_list", { row, col }),
  tableSort: (g, row, col, descending, scope) => invoke("table_sort", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, row, col, descending, scope }),
  /** AutoFilter: action "toggle" | "clear" | "reapply" */
  tableFilter: (action, g) => invoke("table_filter", { action, r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2 }),
  tableFilterList: (row, col) => invoke("table_filter_list", { row, col }),
  tableFilterSet: (row, col, criteria) => invoke("table_filter_set", { row, col, criteria }),
  tableTableGuess: (g) => invoke("table_table_guess", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2 }),
  tableTableCreate: (g, header, style) => invoke("table_table_create", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, header, style }),
  tableTableSet: (id, patch) => invoke("table_table_set", { id, patch }),
  tableTableResize: (id, range) => invoke("table_table_resize", { id, range }),
  tableTableConvert: (id) => invoke("table_table_convert", { id }),
  tableChartInsert: (g, kind, grouping, markers) => invoke("table_chart_insert", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, kind, grouping, markers }),
  tableChartSet: (id, patch) => invoke("table_chart_set", { id, patch }),
  tableChartSource: (id, range) => invoke("table_chart_source", { id, range }),
  tableChartAction: (id, action) => invoke("table_chart_action", { id, action }),
  tablePageInfo: (id) => invoke("table_page_info", { id }),
  tableViewArea: (r1, c1, r2, c2) => invoke("table_view_area", { r1, c1, r2, c2 }),
  tablePageSet: (id, setup) => invoke("table_page_set", { id, setup }),
  tablePrintArea: (id, action, ranges) => invoke("table_print_area", { id, action, ranges }),
  tablePrintTitles: (id, rows, cols) => invoke("table_print_titles", { id, rows, cols }),
  tablePrintData: (all) => invoke("table_print_data", { all }),
  docPropsGet: () => invoke("doc_props_get"),
  docPropsSet: (props) => invoke("doc_props_set", { props }),
  printPages: (pdf, widthMm, heightMm) => invoke("print_pages", { pdf, widthMm, heightMm }),
  pickPdfFile: (suggested) => invoke("pick_pdf_file", { suggested }),
  openFile: (path) => invoke("open_file", { path }),
  tableFreeze: (rows, cols) => invoke("table_freeze", { rows, cols }),
  tableFind: (opts) => invoke("table_find", { opts }),
  tableReplace: (opts, withText, only) => invoke("table_replace", { opts, with: withText, only }),
  tableStructure: (kind, g) => invoke("table_structure", { kind, r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2 }),
  tableMerge: (g, mode, discard) => invoke("table_merge", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, mode, discard }),
  tableFormatCells: (g, spec) => invoke("table_format_cells", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, spec }),
  tableFormatSample: (row, col, code, value = null) => invoke("table_format_sample", { row, col, code, value }),
  tableUnmerge: (g) => invoke("table_unmerge", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2 }),
  tablePainterApply: (g) => invoke("table_painter_apply", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2 }),
  tableFormatOf: (row, col) => invoke("table_format_of", { row, col }),
  /** Sheet tabs: {action: "activate"|"add"|"delete"|"rename"|"move"|"copy"|"hide"|"color", …} */
  tableSheet: (op) => invoke("table_sheet", { op }),
  /** Conditional formatting: the rules (with which touch the selection), set, clear. */
  tableCfRules: (g) => invoke("table_cf_rules", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2 }),
  tableCfSet: (rules, replace) => invoke("table_cf_set", { rules, replace }),
  tableCfClear: (g, all) => invoke("table_cf_clear", { r1: g.r1, c1: g.c1, r2: g.r2, c2: g.c2, all }),
  tableOpen: (path, sep = null) => invoke("table_open", { path, sep }),
  tableSave: (path = null, allowLossy = false) => invoke("table_save", { path, allowLossy }),
  docInfo: () => invoke("doc_info"),
  docIsBlank: () => invoke("doc_is_blank"),
  pickOpenFile: (kind) => invoke("pick_open_file", { kind }),
  pickSaveFile: (suggested, format) => invoke("pick_save_file", { suggested, format }),
  recentFiles: () => invoke("recent_files"),
  closeWindow: () => invoke("close_window"),
  /** Subscribes to a backend event; returns a promise of the unsubscribe function. */
  on: (event, handler) => window.__TAURI__.event.listen(event, handler),
};
