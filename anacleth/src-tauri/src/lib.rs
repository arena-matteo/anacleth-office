//! Anacleth Office. One executable, two modes:
//! - no arguments: the launcher, where the user picks Scribe, Table or Slide;
//! - `--app <scribe|table|slide> [file]`: one editor window for one document.
//! Every document runs in its own process (OQ-009), started by the launcher.

#[cfg(target_os = "linux")]
mod desktop_icon;
mod engine;
mod files;
mod logging;
mod portable;
mod print;
mod scribe;
mod table;
mod web_guard;

use engine::workbook::Workbook;
use portable::{MarkerLocation, Settings};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

const APPS: [&str; 3] = ["scribe", "table", "slide"];

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Mode {
    /// None for the launcher, otherwise "scribe", "table" or "slide".
    app: Option<String>,
    file: Option<String>,
}

pub(crate) struct AppState {
    mode: Mode,
    pub(crate) data_dir: Mutex<Option<(PathBuf, MarkerLocation)>>,
    pub(crate) settings: Mutex<Settings>,
    /// Table: the open workbook (one document per process).
    pub(crate) book: Mutex<Workbook>,
    pub(crate) doc: Mutex<table::Doc>,
    /// Table: the last copy or cut made in this window (GRD-CEL-014).
    pub(crate) clip: Mutex<Option<engine::clipboard::Clip>>,
    /// Table: formats picked up by the Format Painter (GRD-FMT-013).
    pub(crate) painter: Mutex<Option<engine::clipboard::Clip>>,
    /// Scribe: the core's copy of the document being edited.
    pub(crate) scribe: Mutex<scribe::Doc>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StateView {
    mode: Mode,
    data_dir: Option<String>,
    marker_location: Option<MarkerLocation>,
    default_data_dir: String,
    install_dir: String,
    install_writable: bool,
    log_dir: Option<String>,
    /// Author used when the setting is empty (OQ-027 c).
    account_name: String,
    /// Regional format in effect ("it" or "en").
    locale: String,
    settings: Settings,
    version: String,
    platform: String,
}

fn parse_args() -> Mode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    parse_args_from(&args)
}

fn parse_args_from(args: &[String]) -> Mode {
    let mut mode = Mode { app: None, file: None };
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        if arg == "--app" {
            if let Some(name) = it.next() {
                if APPS.contains(&name.as_str()) {
                    mode.app = Some(name.clone());
                }
            }
        } else if !arg.starts_with('-') && mode.file.is_none() {
            mode.file = Some(arg.clone());
        }
    }
    // A file passed without --app picks the editor from its extension.
    if mode.app.is_none() {
        mode.app = mode.file.as_deref().and_then(app_for_file);
    }
    mode.file = mode.file.map(|f| absolute(&f));
    mode
}

/// A relative file name is taken from the folder the user started the program in: an
/// AppImage runs from its own mount point and gives that folder in $OWD.
fn absolute(file: &str) -> String {
    let p = std::path::Path::new(file);
    if p.is_absolute() {
        return file.to_string();
    }
    let base = std::env::var_os("OWD").map(PathBuf::from).or_else(|| std::env::current_dir().ok());
    base.map(|b| b.join(p).display().to_string()).unwrap_or_else(|| file.to_string())
}

/// Which editor opens a file, from its extension.
pub(crate) fn app_for_file(file: &str) -> Option<String> {
    let ext = file.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "docx" | "docm" | "dotx" | "dotm" | "odt" | "rtf" | "txt" => Some("scribe".into()),
        "xlsx" | "xlsm" | "xltx" | "ods" | "csv" | "tsv" => Some("table".into()),
        "pptx" | "pptm" | "potx" | "ppsx" | "odp" => Some("slide".into()),
        _ => None,
    }
}

fn view(state: &AppState) -> StateView {
    let data = state.data_dir.lock().unwrap().clone();
    let install = portable::install_dir();
    StateView {
        mode: state.mode.clone(),
        data_dir: data.as_ref().map(|(p, _)| p.display().to_string()),
        marker_location: data.map(|(_, l)| l),
        default_data_dir: portable::default_data_dir().display().to_string(),
        install_writable: portable::is_writable(&install),
        install_dir: install.display().to_string(),
        log_dir: state
            .data_dir
            .lock()
            .unwrap()
            .as_ref()
            .map(|(p, _)| logging::log_dir(p).display().to_string()),
        account_name: portable::account_name(),
        locale: state.book.lock().unwrap().locale.code().into(),
        settings: state.settings.lock().unwrap().clone(),
        version: env!("CARGO_PKG_VERSION").into(),
        platform: std::env::consts::OS.into(),
    }
}

#[tauri::command]
fn get_state(state: State<AppState>) -> StateView {
    view(&state)
}

/// `async`: blocking dialogs must not run on the main thread (see table::pick_open_file).
#[tauri::command]
async fn pick_folder(app: tauri::AppHandle) -> Option<String> {
    app.dialog()
        .file()
        .blocking_pick_folder()
        .and_then(|p| p.into_path().ok())
        .map(|p| p.display().to_string())
}

#[tauri::command]
fn set_data_dir(path: String, state: State<AppState>) -> Result<StateView, String> {
    let dir = PathBuf::from(path.trim());
    if dir.as_os_str().is_empty() {
        return Err("empty path".into());
    }
    let location = portable::set_data_dir(&dir).inspect_err(|e| log::error!("data folder {}: {e}", dir.display()))?;
    // Keep the settings already chosen (for example the language) in the new folder.
    let settings = state.settings.lock().unwrap().clone();
    portable::save_settings(&dir, &settings)?;
    logging::set_data_dir(&dir, settings.log_retention_days);
    log::info!("data folder set to {} (marker: {})", dir.display(), match location {
        MarkerLocation::Install => "next to the program",
        MarkerLocation::User => "user config folder",
    });
    *state.data_dir.lock().unwrap() = Some((dir, location));
    Ok(view(&state))
}

#[tauri::command]
fn save_settings(mut settings: Settings, state: State<AppState>) -> Result<(), String> {
    logging::set_level(&settings.log_level);
    // The recent list and the one-time notices are written by the editor processes: keep
    // what is on disk, not the (possibly older) copy the interface sent.
    if let Some((dir, _)) = state.data_dir.lock().unwrap().as_ref() {
        let on_disk = portable::load_settings(Some(dir));
        settings.recent = on_disk.recent;
        settings.author_notice_shown |= on_disk.author_notice_shown;
    }
    settings.recent.truncate(settings.recent_max);
    log::info!(
        "settings saved: language={} number_locale={:?} keymap={} log_level={} log_retention_days={} recent_max={} backup_on_save={} author_set={}",
        settings.language,
        settings.number_locale,
        settings.keymap,
        settings.log_level,
        settings.log_retention_days,
        settings.recent_max,
        settings.backup_on_save,
        !settings.author.is_empty()
    );
    *state.settings.lock().unwrap() = settings.clone();
    if let Some((dir, _)) = state.data_dir.lock().unwrap().as_ref() {
        portable::save_settings(dir, &settings)?;
    }
    Ok(())
}

/// Starts a new process of this same program for one document (OQ-009).
#[tauri::command]
fn launch(app: String, file: Option<String>) -> Result<(), String> {
    if !APPS.contains(&app.as_str()) {
        return Err(format!("unknown app {app}"));
    }
    // Inside an AppImage, current_exe() points into the temporary mount; relaunch the AppImage.
    let exe = std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok())
        .ok_or("cannot locate the Anacleth executable")?;
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("--app").arg(&app);
    if let Some(f) = file {
        cmd.arg(f);
    }
    match cmd.spawn() {
        Ok(child) => {
            log::info!("launched {app} as process {}", child.id());
            Ok(())
        }
        Err(e) => {
            log::error!("cannot launch {app}: {e}");
            Err(e.to_string())
        }
    }
}

/// Receives a log line from the web interface. `scope` names the part of the UI.
#[tauri::command]
fn log_event(level: String, scope: String, message: String) {
    let target = format!("anacleth::ui::{scope}");
    let lvl = match level.as_str() {
        "error" => log::Level::Error,
        "warn" => log::Level::Warn,
        "debug" => log::Level::Debug,
        "trace" => log::Level::Trace,
        _ => log::Level::Info,
    };
    log::log!(target: &target, lvl, "{message}");
}

/// Several log lines of the interface at once: [level, scope, message].
#[tauri::command]
fn log_events(lines: Vec<(String, String, String)>) {
    for (level, scope, message) in lines {
        log_event(level, scope, message);
    }
}

#[tauri::command]
fn open_log_folder(app: tauri::AppHandle, state: State<AppState>) -> Result<(), String> {
    let dir = state
        .data_dir
        .lock()
        .unwrap()
        .as_ref()
        .map(|(p, _)| logging::log_dir(p))
        .ok_or("no data folder yet")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    log::debug!("opening log folder {}", dir.display());
    app.opener()
        .open_path(dir.display().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

fn window_title(mode: &Mode) -> String {
    let base = match mode.app.as_deref() {
        Some("scribe") => "Anacleth Scribe",
        Some("table") => "Anacleth Table",
        Some("slide") => "Anacleth Slide",
        _ => return "Anacleth Office".into(),
    };
    match &mode.file {
        Some(f) => {
            let name = PathBuf::from(f).file_name().map(|n| n.to_string_lossy().into_owned());
            format!("{} — {}", name.unwrap_or_else(|| f.clone()), base)
        }
        None => base.into(),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mode = parse_args();
    logging::init(mode.app.as_deref().unwrap_or("launcher"));
    let data_dir = portable::read_data_dir();
    let settings = portable::load_settings(data_dir.as_ref().map(|(p, _)| p.as_path()));
    logging::set_level(&settings.log_level);
    if let Some((dir, _)) = &data_dir {
        logging::set_data_dir(dir, settings.log_retention_days);
    }
    log::info!(
        "start: Anacleth {} on {}/{}, mode={}, file={:?}, program folder={}, data folder={:?}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        mode.app.as_deref().unwrap_or("launcher"),
        mode.file,
        portable::install_dir().display(),
        data_dir.as_ref().map(|(p, _)| p.display().to_string()),
    );
    let book = Workbook::new(portable::sheet_base_name(&settings), engine::locale::Locale::from_code(&portable::effective_locale(&settings)));
    log::info!("regional format: {}", book.locale.code());
    let state = AppState {
        mode: mode.clone(),
        data_dir: Mutex::new(data_dir),
        settings: Mutex::new(settings),
        book: Mutex::new(book),
        doc: Mutex::new(table::Doc::default()),
        clip: Mutex::new(None),
        painter: Mutex::new(None),
        scribe: Mutex::new(scribe::Doc::default()),
    };

    #[cfg(target_os = "linux")]
    {
        desktop_icon::set_app_id();
        desktop_icon::install();
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_state,
            pick_folder,
            set_data_dir,
            save_settings,
            launch,
            log_event,
            log_events,
            open_log_folder,
            scribe::scribe_sync,
            scribe::scribe_restore,
            scribe::scribe_open,
            scribe::scribe_save,
            scribe::scribe_media,
            scribe::scribe_add_image,
            scribe::scribe_pick_images,
            scribe::scribe_clipboard_image,
            scribe::scribe_open_link,
            table::table_set,
            table::table_cells,
            table::table_functions,
            table::table_format,
            table::table_style,
            table::table_border,
            table::table_style_of,
            table::table_size,
            table::table_hide,
            table::table_decimals,
            table::table_clear,
            table::table_stats,
            table::table_undo,
            table::table_copy,
            table::table_paste,
            table::table_clip_cancel,
            table::table_paste_special,
            table::table_painter_pick,
            table::table_painter_apply,
            table::table_merge,
            table::table_structure,
            table::table_fill,
            table::table_clear_parts,
            table::table_zoom,
            table::table_goto,
            table::table_sort,
            table::table_filter,
            table::table_filter_list,
            table::table_filter_set,
            table::table_freeze,
            table::table_find,
            table::table_replace,
            table::table_names,
            table::table_name_set,
            table::table_name_delete,
            table::table_names_from_selection,
            table::table_eval,
            table::table_validation_get,
            table::table_validation_set,
            table::table_validation_list,
            table::table_table_guess,
            table::table_table_create,
            table::table_table_set,
            table::table_table_resize,
            table::table_table_convert,
            table::table_chart_insert,
            table::table_chart_set,
            table::table_chart_source,
            table::table_chart_action,
            table::table_page_info,
            table::table_view_area,
            table::table_page_set,
            table::table_print_area,
            table::table_print_titles,
            table::table_print_data,
            table::doc_props_get,
            table::doc_props_set,
            print::print_pages,
            print::pick_pdf_file,
            print::open_file,
            table::table_unmerge,
            table::table_format_cells,
            table::table_format_sample,
            table::table_format_of,
            table::table_open,
            table::table_sheet,
            table::table_cf_rules,
            table::table_cf_set,
            table::table_cf_clear,
            table::table_save,
            table::doc_info,
            table::doc_is_blank,
            table::pick_open_file,
            table::pick_save_file,
            table::recent_files,
            table::close_window
        ])
        .on_window_event(|window, event| {
            // Unsaved changes: keep the window open and let the interface ask (XCT-ASV).
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<AppState>();
                if window.label() == "editor" && state.doc.lock().unwrap().dirty {
                    api.prevent_close();
                    log::debug!("close requested with unsaved changes");
                    let _ = window.emit("anacleth://close-requested", ());
                }
            }
        })
        .setup(move |app| {
            let (page, label, size) = match mode.app {
                None => ("launcher.html", "launcher", (820.0, 520.0)),
                Some(_) => ("editor.html", "editor", (1200.0, 800.0)),
            };
            WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
                .title(window_title(&mode))
                .inner_size(size.0, size.1)
                .min_inner_size(640.0, 460.0)
                .center()
                .build()?;
            if let Some(w) = app.get_webview_window(label) {
                web_guard::watch(&w);
                let _ = w.set_focus();
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Anacleth")
        .run(|_, event| {
            if let tauri::RunEvent::Exit = event {
                log::info!("exit");
                log::logger().flush();
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn no_arguments_opens_the_launcher() {
        let m = parse_args_from(&[]);
        assert!(m.app.is_none() && m.file.is_none());
    }

    #[test]
    fn app_flag_selects_the_editor() {
        let m = parse_args_from(&args(&["--app", "table"]));
        assert_eq!(m.app.as_deref(), Some("table"));
        assert_eq!(parse_args_from(&args(&["--app", "excel"])).app, None);
    }

    #[test]
    fn file_extension_picks_the_editor() {
        assert_eq!(parse_args_from(&args(&["report.DOCX"])).app.as_deref(), Some("scribe"));
        assert_eq!(parse_args_from(&args(&["budget.ods"])).app.as_deref(), Some("table"));
        assert_eq!(parse_args_from(&args(&["talk.pptx"])).app.as_deref(), Some("slide"));
        let m = parse_args_from(&args(&["--app", "slide", "/tmp/a.pptx"]));
        assert_eq!(m.file.as_deref(), Some("/tmp/a.pptx"));
    }

    #[test]
    fn window_titles_use_product_names() {
        let m = Mode { app: Some("table".into()), file: Some("/x/conti.xlsx".into()) };
        assert_eq!(window_title(&m), "conti.xlsx — Anacleth Table");
        assert_eq!(window_title(&Mode { app: None, file: None }), "Anacleth Office");
    }
}
