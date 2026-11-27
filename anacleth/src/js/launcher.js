// Launcher: first-start data folder, app picker, settings.
import { backend } from "./bridge.js";
import { resolveLanguage, setLanguage, t } from "./i18n.js";
import { installGlobalHandlers, logger } from "./log.js";
import { GLYPHS } from "./glyphs.js";

installGlobalHandlers("launcher");
const log = logger("launcher");

const $ = (id) => document.getElementById(id);
let state = null;

function render() {
  const hasData = Boolean(state.dataDir);
  $("setup").classList.toggle("hidden", hasData);
  $("picker").classList.toggle("hidden", !hasData);
  $("btn-settings").classList.toggle("hidden", !hasData);
  $("setup-path").textContent = state.defaultDataDir;
  $("setup-note").classList.toggle("hidden", state.installWritable);
  $("footer").textContent = `${t("footer.version", { v: state.version })} · ${state.platform}`;
  $("set-lang").value = state.settings.language;
  $("set-keymap").value = state.settings.keymap;
  $("set-region").value = state.settings.number_locale ?? "";
  $("set-loglevel").value = state.settings.log_level;
  $("set-logdays").value = state.settings.log_retention_days;
  $("set-author").value = state.settings.author ?? "";
  $("set-author").placeholder = state.accountName;
  $("set-author-hint").textContent = t("settings.author.hint", { name: state.accountName });
  $("set-recentmax").value = state.settings.recent_max;
  $("set-backup").checked = Boolean(state.settings.backup_on_save);
  $("set-data").textContent = state.dataDir ?? "";
  $("set-marker").textContent = state.markerLocation
    ? t(`settings.marker.${state.markerLocation}`)
    : "";
}

/** Recent files from every app, newest first; a click opens the file in its app. */
async function renderRecent() {
  const items = state.dataDir ? await backend.recentFiles().catch(() => []) : [];
  $("recent").classList.toggle("hidden", !state.dataDir);
  $("recent-empty").classList.toggle("hidden", items.length > 0);
  const list = $("recent-list");
  list.replaceChildren();
  for (const item of items) {
    const li = document.createElement("li");
    const b = document.createElement("button");
    b.disabled = !item.exists || !item.app;
    b.className = item.exists ? "" : "missing";
    b.title = item.exists ? item.path : `${item.path} — ${t("recent.missing")}`;
    b.innerHTML = `<span class="tile small ${item.app ?? ""}">${GLYPHS[item.app] ?? ""}</span><span class="text"><span class="name"></span><span class="where"></span></span>`;
    b.querySelector(".name").textContent = item.name;
    b.querySelector(".where").textContent = item.path;
    b.addEventListener("click", async () => {
      log.info(`user opened recent file in ${item.app}`, { path: item.path });
      toast(t("launcher.started", { app: t(`app.${item.app}`) }));
      try {
        await backend.launch(item.app, item.path);
      } catch (e) {
        toast(t("launcher.error", { msg: String(e) }));
      }
    });
    li.append(b);
    list.append(li);
  }
}

function showError(msg) {
  const el = $("setup-error");
  el.textContent = msg;
  el.classList.remove("hidden");
}

async function chooseDataDir(path) {
  try {
    state = await backend.setDataDir(path);
    log.info("data folder chosen", { path });
    render();
    renderRecent();
  } catch (e) {
    showError(String(e));
  }
}

async function saveSettings() {
  await backend.saveSettings(state.settings);
}

function toast(msg) {
  const el = $("toast");
  el.textContent = msg;
  clearTimeout(toast.timer);
  toast.timer = setTimeout(() => (el.textContent = ""), 4000);
}

async function init() {
  document.querySelectorAll("[data-glyph]").forEach((el) => (el.innerHTML = GLYPHS[el.dataset.glyph]));
  state = await backend.getState();
  log.info("launcher ready", { dataDir: state.dataDir, language: state.settings.language, platform: state.platform });
  state.settings.language = resolveLanguage(state.settings.language);
  setLanguage(state.settings.language);
  render();
  renderRecent();
  // Files opened or saved in the editors appear here when the launcher gets the focus back.
  window.addEventListener("focus", renderRecent);

  $("setup-use").addEventListener("click", () => chooseDataDir(state.defaultDataDir));
  $("setup-browse").addEventListener("click", async () => {
    const dir = await backend.pickFolder();
    if (dir) chooseDataDir(dir);
  });

  document.querySelectorAll(".apps .app").forEach((card) =>
    card.addEventListener("click", async () => {
      const app = card.dataset.app;
      log.info(`user opened ${app}`);
      toast(t("launcher.started", { app: t(`app.${app}`) }));
      try {
        await backend.launch(app);
      } catch (e) {
        toast(t("launcher.error", { msg: String(e) }));
      }
    }),
  );

  $("btn-settings").addEventListener("click", () => {
    log.debug("settings opened");
    $("settings").classList.remove("hidden");
  });
  $("set-close").addEventListener("click", () => $("settings").classList.add("hidden"));
  $("settings").addEventListener("click", (e) => {
    if (e.target === $("settings")) $("settings").classList.add("hidden");
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") $("settings").classList.add("hidden");
  });
  $("set-lang").addEventListener("change", async (e) => {
    state.settings.language = e.target.value;
    setLanguage(state.settings.language);
    render();
    await saveSettings();
  });
  $("set-region").addEventListener("change", async (e) => {
    state.settings.number_locale = e.target.value;
    await saveSettings();
  });
  $("set-keymap").addEventListener("change", async (e) => {
    state.settings.keymap = e.target.value;
    await saveSettings();
  });
  $("set-loglevel").addEventListener("change", async (e) => {
    state.settings.log_level = e.target.value;
    await saveSettings();
  });
  $("set-logdays").addEventListener("change", async (e) => {
    const days = Math.max(0, Math.min(365, parseInt(e.target.value, 10) || 0));
    e.target.value = days;
    state.settings.log_retention_days = days;
    await saveSettings();
  });
  $("set-author").addEventListener("change", async (e) => {
    state.settings.author = e.target.value.trim();
    await saveSettings();
  });
  $("set-recentmax").addEventListener("change", async (e) => {
    const n = Math.max(0, Math.min(50, parseInt(e.target.value, 10) || 0));
    e.target.value = n;
    state.settings.recent_max = n;
    await saveSettings();
    renderRecent();
  });
  $("set-backup").addEventListener("change", async (e) => {
    state.settings.backup_on_save = e.target.checked;
    await saveSettings();
  });
  $("set-openlogs").addEventListener("click", () => backend.openLogFolder().catch((err) => toast(String(err))));
  $("set-change").addEventListener("click", async () => {
    const dir = await backend.pickFolder();
    if (dir) chooseDataDir(dir);
  });
}

init();
