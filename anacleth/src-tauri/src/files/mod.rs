//! File formats and safe saving (GRD-IO-*, XCT-ASV-004/005, OQ-027 e/f).

pub mod csv;
pub mod docx;
pub mod docx_styles;
pub mod docx_sections;
pub mod docx_tables;
pub mod docx_images;
pub mod docx_toc;
pub mod docx_notes;
pub mod xlsx;
pub mod xlsx_styles;
pub mod xlsx_charts;

use std::fs;
use std::path::{Path, PathBuf};

/// Writes a file without ever leaving a half-written document:
/// 1. write to a temporary file in the same folder, then rename it over the target;
/// 2. if renaming is not possible there (some removable or network drives), keep a temporary
///    copy of the old file, overwrite the target, then delete the copy (OQ-027 f).
pub fn safe_write(target: &Path, write: impl Fn(&Path) -> Result<(), String>) -> Result<(), String> {
    let dir = target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let name = target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = dir.join(format!(".~{name}.{}.tmp", std::process::id()));
    write(&tmp)?;
    match fs::rename(&tmp, target) {
        Ok(()) => Ok(()),
        Err(rename_err) => {
            log::warn!("atomic replace failed for {} ({rename_err}); using copy-then-overwrite", target.display());
            let keep = dir.join(format!(".~{name}.{}.old", std::process::id()));
            let had_old = target.exists();
            if had_old {
                fs::copy(target, &keep).map_err(|e| format!("cannot protect the old file: {e}"))?;
            }
            let result = fs::copy(&tmp, target).map(|_| ()).map_err(|e| e.to_string());
            let _ = fs::remove_file(&tmp);
            match result {
                Ok(()) => {
                    if had_old {
                        let _ = fs::remove_file(&keep);
                    }
                    Ok(())
                }
                Err(e) => {
                    if had_old {
                        let _ = fs::copy(&keep, target);
                        let _ = fs::remove_file(&keep);
                    }
                    Err(e)
                }
            }
        }
    }
}

/// Copies the previous version into `<data folder>/backup/` with date and time in the name
/// (OQ-027 e). Errors are logged, not raised: a missing backup must not block saving.
pub fn backup_previous(target: &Path, data_dir: &Path) -> Option<PathBuf> {
    if !target.exists() {
        return None;
    }
    let dir = data_dir.join("backup");
    let _ = fs::create_dir_all(&dir);
    let stem = target.file_stem()?.to_string_lossy().into_owned();
    let ext = target.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S");
    let dest = dir.join(format!("{stem}_{stamp}{ext}"));
    match fs::copy(target, &dest) {
        Ok(_) => Some(dest),
        Err(e) => {
            log::warn!("backup of {} failed: {e}", target.display());
            None
        }
    }
}

pub fn extension(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_write_replaces_content_and_leaves_no_temp_files() {
        let dir = std::env::temp_dir().join(format!("anacleth-safe-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("doc.txt");
        fs::write(&target, "old").unwrap();
        safe_write(&target, |p| fs::write(p, "new").map_err(|e| e.to_string())).unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "new");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        // A failing writer leaves the old file untouched.
        assert!(safe_write(&target, |_| Err("boom".into())).is_err());
        assert_eq!(fs::read_to_string(&target).unwrap(), "new");
        let data = dir.join("data");
        let b = backup_previous(&target, &data).unwrap();
        assert!(b.starts_with(data.join("backup")) && fs::read_to_string(b).unwrap() == "new");
        let _ = fs::remove_dir_all(dir);
    }
}
