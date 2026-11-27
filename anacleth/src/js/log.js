// Interface-side diagnostic log (XCT-LOG-001). Lines go to the same daily file as the Rust
// core, tagged "anacleth::ui::<scope>". Uncaught errors and rejected promises are captured.
// Filtering by level happens in the core (Settings › Diagnostic log).

// Lines are sent in batches (one call to the core every FLUSH_MS, at once for errors and
// warnings): a call per line made every cursor move slower. Each batched line carries the
// time the interface logged it.
const FLUSH_MS = 300;
let queue = [];
let timer = null;

function flush() {
  clearTimeout(timer);
  timer = null;
  if (!queue.length) return;
  const lines = queue;
  queue = [];
  try {
    window.__TAURI__.core.invoke("log_events", { lines }).catch(() => {});
  } catch {
    // Backend not available (for example a preview in a plain browser): ignore.
  }
}

const clock = () => {
  const d = new Date();
  const p = (n, w = 2) => String(n).padStart(w, "0");
  return `${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}.${p(d.getMilliseconds(), 3)}`;
};

const send = (level, scope, message) => {
  queue.push([level, scope, `${String(message)} (ui ${clock()})`]);
  if (level === "error" || level === "warn" || queue.length > 200) flush();
  else if (!timer) timer = setTimeout(flush, FLUSH_MS);
};

window.addEventListener("pagehide", flush);
window.addEventListener("beforeunload", flush);

function format(message, data) {
  if (data === undefined) return message;
  try {
    return `${message} ${JSON.stringify(data)}`;
  } catch {
    return `${message} ${String(data)}`;
  }
}

/** Returns a logger bound to a scope, e.g. logger("launcher").info("started", {app}). */
export function logger(scope) {
  const at = (level) => (message, data) => send(level, scope, format(message, data));
  return { error: at("error"), warn: at("warn"), info: at("info"), debug: at("debug"), trace: at("trace") };
}

let installed = false;

/** Captures uncaught errors and unhandled promise rejections of this window. */
export function installGlobalHandlers(scope) {
  if (installed) return;
  installed = true;
  const log = logger(scope);
  window.addEventListener("error", (e) => {
    // Harmless browser notice (a layout settled over two frames): not an error of ours
    if (String(e.message).includes("ResizeObserver loop")) return;
    const where = e.filename ? ` at ${e.filename.split("/").pop()}:${e.lineno}:${e.colno}` : "";
    log.error(`uncaught error: ${e.message}${where}`, e.error?.stack ? { stack: e.error.stack } : undefined);
  });
  window.addEventListener("unhandledrejection", (e) => {
    const r = e.reason;
    log.error(`unhandled promise rejection: ${r?.message ?? r}`, r?.stack ? { stack: r.stack } : undefined);
  });
}

/** Logs when the interface stops responding for a while (a long task blocked it), so that
 *  reports of sluggishness can be traced to what was going on. Only while the window is
 *  visible and focused: hidden windows have their timers slowed down on purpose. */
export function watchStalls(scope, thresholdMs = 300) {
  const log = logger(scope);
  const tick = 100;
  let last = performance.now();
  setInterval(() => {
    const now = performance.now();
    const late = now - last - tick;
    last = now;
    if (late > thresholdMs && document.visibilityState === "visible" && document.hasFocus()) {
      log.info(`interface stalled for ${Math.round(late)} ms`);
    }
  }, tick);
}
