//! Portable data folder (SHL-PRT-001/002, OQ-005): the user chooses where Anacleth keeps
//! its data, and a small marker file next to the program remembers that choice. When the
//! program folder is read-only, the marker goes to the per-user config folder instead.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const MARKER_FILE: &str = "anacleth-data.txt";
const SETTINGS_FILE: &str = "settings.json";
const DATA_SUBDIRS: [&str; 7] = ["templates", "recovery", "dictionaries", "fonts", "themes", "logs", "backup"];

/// Folder the user sees as "where Anacleth is": the AppImage file's folder on Linux,
/// the folder containing the .app bundle on macOS, the executable's folder elsewhere.
pub fn install_dir() -> PathBuf {
    if let Some(appimage) = std::env::var_os("APPIMAGE") {
        if let Some(parent) = Path::new(&appimage).parent() {
            return parent.to_path_buf();
        }
    }
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("."));
    let dir = exe.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."));
    // macOS: <dir>/Anacleth.app/Contents/MacOS/anacleth -> <dir>
    if dir.ends_with("Contents/MacOS") {
        if let Some(bundle_parent) = dir.ancestors().nth(3) {
            return bundle_parent.to_path_buf();
        }
    }
    dir
}

fn user_marker_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("Anacleth").join(MARKER_FILE))
}

pub fn default_data_dir() -> PathBuf {
    install_dir().join("AnaclethData")
}

/// Where the marker was found: next to the program, or in the user config folder.
#[derive(Serialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MarkerLocation {
    Install,
    User,
}

/// Reads the marker (program folder first, then user folder) and resolves the data folder.
/// Relative paths are relative to the program folder, so a USB stick keeps working when
/// its drive letter or mount point changes.
pub fn read_data_dir() -> Option<(PathBuf, MarkerLocation)> {
    let candidates = [
        (Some(install_dir().join(MARKER_FILE)), MarkerLocation::Install),
        (user_marker_path(), MarkerLocation::User),
    ];
    for (path, location) in candidates {
        let Some(path) = path else { continue };
        let Ok(text) = fs::read_to_string(&path) else { continue };
        let line = text.lines().next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let p = PathBuf::from(line);
        let resolved = if p.is_absolute() { p } else { install_dir().join(p) };
        return Some((resolved, location));
    }
    None
}

pub fn is_writable(dir: &Path) -> bool {
    let probe = dir.join(".anacleth-write-test");
    match fs::write(&probe, b"") {
        Ok(()) => {
            let _ = fs::remove_file(probe);
            true
        }
        Err(_) => false,
    }
}

/// Creates the data folder layout and stores the marker. Returns where the marker went.
pub fn set_data_dir(chosen: &Path) -> Result<MarkerLocation, String> {
    fs::create_dir_all(chosen).map_err(|e| format!("cannot create {}: {e}", chosen.display()))?;
    if !is_writable(chosen) {
        return Err(format!("{} is not writable", chosen.display()));
    }
    for sub in DATA_SUBDIRS {
        fs::create_dir_all(chosen.join(sub)).map_err(|e| e.to_string())?;
    }
    let install = install_dir();
    // Store a relative path when the data folder sits below the program folder (portable).
    let stored = match chosen.strip_prefix(&install) {
        Ok(rel) if !rel.as_os_str().is_empty() => rel.to_path_buf(),
        _ => chosen.to_path_buf(),
    };
    let content = format!("{}\n", stored.display());
    if fs::write(install.join(MARKER_FILE), &content).is_ok() {
        return Ok(MarkerLocation::Install);
    }
    let user = user_marker_path().ok_or("no user config folder available")?;
    if let Some(parent) = user.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&user, content).map_err(|e| e.to_string())?;
    Ok(MarkerLocation::User)
}

/// User settings stored as JSON in the data folder. Unknown keys are kept so that newer
/// versions can add settings without older ones dropping them.
#[derive(Serialize, Deserialize, Clone)]
pub struct Settings {
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_keymap")]
    pub keymap: String,
    #[serde(default)]
    pub recent: Vec<String>,
    #[serde(default = "default_recent_max")]
    pub recent_max: usize,
    /// Diagnostic log detail: "error", "warn", "info", "debug" or "trace" (XCT-LOG-002).
    #[serde(default = "default_log_level")]
    pub log_level: String,
    /// Days of log files to keep; 0 keeps them all.
    #[serde(default = "default_log_retention")]
    pub log_retention_days: u32,
    /// Regional format for numbers, dates and formulas: "it", "en", or empty to follow
    /// the interface language (OQ-021).
    #[serde(default)]
    pub number_locale: String,
    /// Author written into saved files; empty = the OS account name (OQ-027 c).
    #[serde(default)]
    pub author: String,
    /// The reminder about the automatic author name was shown once already.
    #[serde(default)]
    pub author_notice_shown: bool,
    /// Copy the previous version to `<data folder>/backup/` before overwriting (OQ-027 e).
    #[serde(default)]
    pub backup_on_save: bool,
    /// Pasting from another app asks for confirmation above this size (OQ-027 d).
    #[serde(default = "default_paste_confirm_mb")]
    pub paste_confirm_mb: u32,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

fn default_paste_confirm_mb() -> u32 {
    50
}

/// The regional format in effect: the setting, else the interface language, else the
/// system language (LANG / LC_ALL), else English.
pub fn effective_locale(s: &Settings) -> String {
    for v in [&s.number_locale, &s.language] {
        if !v.is_empty() {
            return v.clone();
        }
    }
    let sys = ["LC_ALL", "LC_NUMERIC", "LANG"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty())).unwrap_or_default();
    if sys.to_ascii_lowercase().starts_with("it") { "it".into() } else { "en".into() }
}

/// What new sheets are called in the interface language ("Foglio1", "Sheet1").
pub fn sheet_base_name(s: &Settings) -> &'static str {
    let lang = if s.language.is_empty() {
        ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty())).unwrap_or_default()
    } else {
        s.language.clone()
    };
    if lang.to_ascii_lowercase().starts_with("it") { "Foglio" } else { "Sheet" }
}

/// The OS account name, used as author when none is set.
pub fn account_name() -> String {
    ["USER", "USERNAME", "LOGNAME"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
        .unwrap_or_else(|| "Anacleth".into())
}

/// Puts a file at the top of the recent list. Re-reads the settings from disk first,
/// because other Anacleth windows (other processes) may have changed the list meanwhile.
pub fn add_recent(data_dir: &Path, file: &Path) -> Settings {
    let mut s = load_settings(Some(data_dir));
    let f = file.display().to_string();
    s.recent.retain(|r| r != &f);
    if s.recent_max > 0 {
        s.recent.insert(0, f);
    }
    s.recent.truncate(s.recent_max);
    if let Err(e) = save_settings(data_dir, &s) {
        log::warn!("cannot update the recent files list: {e}");
    }
    s
}

fn default_language() -> String {
    String::new() // empty = follow the system language on first start
}
fn default_keymap() -> String {
    "office".into()
}
fn default_recent_max() -> usize {
    10 // OQ-027 (b)
}
fn default_log_level() -> String {
    "info".into()
}
fn default_log_retention() -> u32 {
    14
}

impl Default for Settings {
    fn default() -> Self {
        serde_json::from_str("{}").expect("defaults")
    }
}

pub fn load_settings(data_dir: Option<&Path>) -> Settings {
    data_dir
        .and_then(|d| fs::read_to_string(d.join(SETTINGS_FILE)).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Writes settings atomically: temporary file, then rename over the old one.
pub fn save_settings(data_dir: &Path, settings: &Settings) -> Result<(), String> {
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    let tmp = data_dir.join(format!("{SETTINGS_FILE}.tmp"));
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, data_dir.join(SETTINGS_FILE)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_folder_below_the_program_is_stored_relative() {
        // The test binary's folder plays the role of the program folder.
        let install = install_dir();
        let chosen = install.join("AnaclethData-test");
        let marker = install.join(MARKER_FILE);
        let _ = fs::remove_file(&marker);
        let loc = set_data_dir(&chosen).expect("set data dir");
        assert!(loc == MarkerLocation::Install);
        assert_eq!(fs::read_to_string(&marker).unwrap().trim(), "AnaclethData-test");
        let (resolved, _) = read_data_dir().expect("marker readable");
        assert_eq!(resolved, chosen);
        for sub in DATA_SUBDIRS {
            assert!(chosen.join(sub).is_dir());
        }
        let mut s = Settings::default();
        s.language = "it".into();
        s.extra.insert("future_key".into(), serde_json::json!(true));
        save_settings(&chosen, &s).unwrap();
        let back = load_settings(Some(&chosen));
        assert_eq!(back.language, "it");
        assert_eq!(back.recent_max, 10);
        assert_eq!(back.extra.get("future_key"), Some(&serde_json::json!(true)));
        assert_eq!(back.paste_confirm_mb, 50);
        assert!(!back.backup_on_save);
        for i in 0..12 {
            add_recent(&chosen, Path::new(&format!("/x/{i}.xlsx")));
        }
        let s = add_recent(&chosen, Path::new("/x/5.xlsx"));
        assert_eq!(s.recent.len(), 10);
        assert_eq!(s.recent[0], "/x/5.xlsx");
        assert_eq!(s.recent.iter().filter(|r| r.as_str() == "/x/5.xlsx").count(), 1);
        assert_eq!(s.language, "it");
        let _ = fs::remove_file(&marker);
        let _ = fs::remove_dir_all(&chosen);
    }
}
