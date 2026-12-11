//! アプリデータの場所(Python 版 `paths.py` と同じ規則)。
use std::path::{Path, PathBuf};

pub const DATA_DIR_ENV: &str = "FTP_AUTOSYNC_DATA_DIR";

pub fn app_data_dir() -> PathBuf {
    if let Ok(v) = std::env::var(DATA_DIR_ENV) {
        if !v.trim().is_empty() {
            return PathBuf::from(v.trim());
        }
    }
    if let Ok(v) = std::env::var("LOCALAPPDATA") {
        if !v.is_empty() {
            return Path::new(&v).join("FTPAutoSync");
        }
    }
    let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_else(|_| ".".into());
    Path::new(&home).join(".ftp_auto_sync")
}

/// `path`(存在するもの)を `root` からの相対セグメントにする。root の外なら None。
pub fn rel_parts(path: &Path, root: &Path) -> Option<Vec<String>> {
    let p = std::fs::canonicalize(path).ok()?;
    let r = std::fs::canonicalize(root).ok()?;
    let rel = p.strip_prefix(&r).ok()?;
    Some(rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect())
}
