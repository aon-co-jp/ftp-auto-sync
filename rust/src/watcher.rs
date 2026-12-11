//! フォルダ監視とデバウンスつきアップロード(`ftp_watcher.py` の `DebouncedUploader`・`WatcherService` の移植)。
use crate::anchor::Mapping;
use crate::config::Config;
use crate::ftpx;
use crate::scope::should_skip;
use notify::{recommended_watcher, Event, EventKind, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::sync::{atomic::{AtomicBool, Ordering}, Arc};
use std::time::{Duration, Instant};

/// 1 ファイルをアップロードする(接続は毎回張る。Python 版と同じ)。
pub fn upload_one(cfg: &Config, root: &Path, mapping: &Mapping, path: &Path) -> Result<bool, String> {
    let mode = cfg.sync.multi_deploy_mode.trim().to_lowercase();
    if mode == "additional" || mode == "targets_only" {
        return crate::multi::run(cfg, root, mapping, path, &mode);
    }
    let mut ftp = ftpx::connect(&cfg.ftp)?;
    let r = ftpx::upload_file(&mut ftp, path, root, mapping, &cfg.sync);
    let _ = ftp.quit();
    r
}

/// 監視を開始する。`stop` が true になるまで戻らない。
pub fn run(cfg: &Config, mapping: &Mapping, stop: Arc<AtomicBool>) -> Result<(), String> {
    let root = std::fs::canonicalize(&cfg.sync.local_root).map_err(|e| format!("local_root が存在しません: {}: {e}", cfg.sync.local_root))?;
    if !root.is_dir() {
        return Err(format!("local_root がフォルダではありません: {}", root.display()));
    }
    ftpx::test_login(&cfg.ftp)?;
    log::info!("FTP ログイン確認(NOOP)に成功しました。");
    if cfg.sync.ai_rewrite_on_upload || cfg.sync.v2_git_ai_prompt {
        log::warn!("AI 書き換え・Git 補助は Rust 版の中核では未対応です(無視します)。");
    }

    let (tx, rx) = channel::<Event>();
    let mut watcher = recommended_watcher(move |res: notify::Result<Event>| {
        if let Ok(ev) = res {
            let _ = tx.send(ev);
        }
    })
    .map_err(|e| e.to_string())?;
    let mode = if cfg.sync.recursive { RecursiveMode::Recursive } else { RecursiveMode::NonRecursive };
    watcher.watch(&root, mode).map_err(|e| e.to_string())?;
    log::info!("監視開始: {} (recursive={}) -> FTP {}:{}", root.display(), cfg.sync.recursive, cfg.ftp.host, cfg.ftp.port);

    let debounce = Duration::from_secs_f64(cfg.sync.debounce_seconds.max(0.0));
    let mut pending: HashMap<PathBuf, Instant> = HashMap::new();
    while !stop.load(Ordering::Relaxed) {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(ev) => {
                if matches!(ev.kind, EventKind::Create(_) | EventKind::Modify(_)) {
                    for p in ev.paths {
                        if p.is_file() && !should_skip(&p, &root, &cfg.sync, mapping) {
                            pending.insert(p, Instant::now());
                        }
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        let due: Vec<PathBuf> = pending.iter().filter(|(_, t)| t.elapsed() >= debounce).map(|(p, _)| p.clone()).collect();
        for p in due {
            pending.remove(&p);
            if let Err(e) = upload_one(cfg, &root, mapping, &p) {
                log::error!("アップロード失敗: {}: {e}", p.display());
            }
        }
    }
    log::info!("監視を終了しました。");
    Ok(())
}
