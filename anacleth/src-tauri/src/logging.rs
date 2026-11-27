//! Diagnostic log (XCT-LOG-001/002). One file per day in `<data folder>/logs/`, shared by the
//! launcher and every editor process. Each line carries the time, level, process role and
//! pid, source module and message, so a support session can follow one user action across
//! processes:
//!
//! `2026-11-16T21:03:12.345+01:00 INFO  [table#4521] anacleth::launch: opened conti.xlsx`
//!
//! Until the data folder is known, lines are kept in memory and written as soon as it is.

use chrono::Local;
use log::{Level, LevelFilter, Log, Metadata, Record};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const FILE_PREFIX: &str = "anacleth-";
const FILE_SUFFIX: &str = ".log";
const MAX_PENDING: usize = 2000;
/// One day's file is capped; past this size, further lines go to a numbered continuation.
const MAX_FILE_BYTES: u64 = 20 * 1024 * 1024;

struct Sink {
    dir: Option<PathBuf>,
    file: Option<(String, File, u64)>, // (file name, handle, bytes written)
    pending: Vec<String>,
}

pub struct FileLogger {
    role: String,
    sink: Mutex<Sink>,
}

static LOGGER: std::sync::OnceLock<FileLogger> = std::sync::OnceLock::new();

/// Installs the logger. `role` is "launcher", "scribe", "table" or "slide".
pub fn init(role: &str) {
    let logger = LOGGER.get_or_init(|| FileLogger {
        role: format!("{role}#{}", std::process::id()),
        sink: Mutex::new(Sink { dir: None, file: None, pending: Vec::new() }),
    });
    if log::set_logger(logger).is_ok() {
        log::set_max_level(LevelFilter::Info);
    }
    std::panic::set_hook(Box::new(|info| {
        let location = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let payload = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown panic".into());
        log::error!(target: "anacleth::panic", "PANIC at {location}: {payload}");
        log::logger().flush();
    }));
}

/// Parses "error" | "warn" | "info" | "debug" | "trace" (anything else: info).
pub fn parse_level(s: &str) -> LevelFilter {
    match s.to_ascii_lowercase().as_str() {
        "off" => LevelFilter::Off,
        "error" => LevelFilter::Error,
        "warn" => LevelFilter::Warn,
        "debug" => LevelFilter::Debug,
        "trace" => LevelFilter::Trace,
        _ => LevelFilter::Info,
    }
}

pub fn set_level(level: &str) {
    log::set_max_level(parse_level(level));
}

/// Points the logger at `<data folder>/logs`, writes buffered lines and prunes old files.
pub fn set_data_dir(data_dir: &Path, retention_days: u32) {
    let dir = data_dir.join("logs");
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    prune(&dir, retention_days);
    if let Some(logger) = LOGGER.get() {
        let mut sink = logger.sink.lock().unwrap();
        sink.dir = Some(dir);
        sink.file = None;
        let pending = std::mem::take(&mut sink.pending);
        for line in pending {
            write_line(&mut sink, &line);
        }
    }
}

pub fn log_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("logs")
}

/// Deletes log files older than `retention_days` (0 keeps everything).
fn prune(dir: &Path, retention_days: u32) {
    if retention_days == 0 {
        return;
    }
    let cutoff = Local::now().date_naive() - chrono::Duration::days(retention_days as i64);
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(date) = name
            .strip_prefix(FILE_PREFIX)
            .and_then(|rest| rest.get(..10))
            .and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        else {
            continue;
        };
        if date < cutoff {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn file_name_for_today(part: u32) -> String {
    let day = Local::now().format("%Y-%m-%d");
    if part == 0 {
        format!("{FILE_PREFIX}{day}{FILE_SUFFIX}")
    } else {
        format!("{FILE_PREFIX}{day}.{part}{FILE_SUFFIX}")
    }
}

fn write_line(sink: &mut Sink, line: &str) {
    let Some(dir) = sink.dir.clone() else {
        if sink.pending.len() < MAX_PENDING {
            sink.pending.push(line.to_string());
        }
        return;
    };
    let today = file_name_for_today(0);
    let rotate = match &sink.file {
        None => true,
        Some((name, _, bytes)) => !name.starts_with(&today[..today.len() - FILE_SUFFIX.len()]) || *bytes > MAX_FILE_BYTES,
    };
    if rotate {
        let mut part = 0;
        sink.file = loop {
            let name = file_name_for_today(part);
            let path = dir.join(&name);
            let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            if size > MAX_FILE_BYTES && part < 50 {
                part += 1;
                continue;
            }
            break OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .ok()
                .map(|f| (name, f, size));
        };
    }
    if let Some((_, file, bytes)) = sink.file.as_mut() {
        // One write per line keeps lines from different processes intact (append mode).
        let data = format!("{line}\n");
        if file.write_all(data.as_bytes()).is_ok() {
            *bytes += data.len() as u64;
        }
    }
}

/// Formats one log line (also used for lines coming from the web interface).
pub fn format_line(role: &str, level: Level, target: &str, message: &str) -> String {
    let time = Local::now().format("%Y-%m-%dT%H:%M:%S%.3f%:z");
    // Keep one event per line: escape embedded newlines.
    let message = message.replace('\r', "").replace('\n', "\\n");
    format!("{time} {level:<5} [{role}] {target}: {message}")
}

impl Log for FileLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= log::max_level()
            // Libraries are only interesting when they warn or fail.
            && (metadata.target().starts_with("anacleth") || metadata.level() <= Level::Warn)
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let line = format_line(&self.role, record.level(), record.target(), &record.args().to_string());
        if cfg!(debug_assertions) {
            eprintln!("{line}");
        }
        let mut sink = self.sink.lock().unwrap();
        write_line(&mut sink, &line);
    }

    fn flush(&self) {
        if let Ok(mut sink) = self.sink.lock() {
            if let Some((_, file, _)) = sink.file.as_mut() {
                let _ = file.flush();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_have_time_level_role_target() {
        let l = format_line("table#42", Level::Warn, "anacleth::ui", "a\nb");
        assert!(l.contains(" WARN  [table#42] anacleth::ui: a\\nb"), "{l}");
        assert!(l.as_bytes()[4] == b'-' && l.contains('T'));
    }

    #[test]
    fn levels_parse() {
        assert_eq!(parse_level("DEBUG"), LevelFilter::Debug);
        assert_eq!(parse_level("nonsense"), LevelFilter::Info);
        assert_eq!(parse_level("off"), LevelFilter::Off);
    }

    #[test]
    fn prune_removes_only_old_files() {
        let dir = std::env::temp_dir().join(format!("anacleth-log-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let old = dir.join("anacleth-2001-01-01.log");
        let today = dir.join(file_name_for_today(0));
        let other = dir.join("notes.txt");
        for p in [&old, &today, &other] {
            fs::write(p, "x").unwrap();
        }
        prune(&dir, 14);
        assert!(!old.exists() && today.exists() && other.exists());
        let _ = fs::remove_dir_all(dir);
    }
}
