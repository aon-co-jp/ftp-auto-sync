//! 同期対象かどうかの判定(`sync_scope.py` と `ftp_watcher.should_skip` の移植)。
use crate::anchor::{pick_anchor_auto, split_local_at_anchor, upload_path_parts_for_file, Mapping};
use crate::config::SyncCfg;
use crate::paths::{app_data_dir, rel_parts};
use std::path::Path;

fn norm_rel(s: &str) -> String {
    s.trim().replace('\\', "/").trim_matches('/').to_string()
}

fn under_prefix(rel: &str, root: &str) -> bool {
    let r = norm_rel(rel);
    let p = norm_rel(root);
    !p.is_empty() && (r == p || r.starts_with(&format!("{p}/")))
}

fn roots(list: &[String]) -> Vec<String> {
    list.iter().map(|s| norm_rel(s)).filter(|s| !s.is_empty()).collect()
}

fn is_under_app_datadir(path: &Path) -> bool {
    match (std::fs::canonicalize(path), std::fs::canonicalize(app_data_dir())) {
        (Ok(p), Ok(d)) => p.starts_with(d),
        _ => false,
    }
}

fn rel_has_domain_like_folder(rel: &str, path_is_file: bool) -> bool {
    let parts: Vec<&str> = rel.split('/').filter(|p| !p.is_empty()).collect();
    let dirs: &[&str] = if path_is_file && !parts.is_empty() { &parts[..parts.len() - 1] } else { &parts[..] };
    dirs.iter().any(|s| s.contains('.'))
}

/// true のとき自動同期の対象外。優先: ★除外 → 〻同期(ドメイン要件免除) → アプリデータ配下 → ドメイン風フォルダ。
pub fn should_skip_sync_scope(path: &Path, local_root: &Path, cfg: &SyncCfg) -> bool {
    let Some(parts) = rel_parts(path, local_root) else { return true };
    let rel = parts.join("/");
    if roots(&cfg.sync_star_exclude_rel_roots).iter().any(|s| under_prefix(&rel, s)) {
        return true;
    }
    if roots(&cfg.sync_mark_include_rel_roots).iter().any(|m| under_prefix(&rel, m)) {
        return false;
    }
    if cfg.sync_skip_under_app_datadir && is_under_app_datadir(path) {
        return true;
    }
    if cfg.sync_default_domain_scope && !rel_has_domain_like_folder(&rel, path.is_file()) {
        return true;
    }
    false
}

fn depth_limit(cfg: &SyncCfg) -> Option<usize> {
    if cfg.max_sync_directory_depth < 0 { None } else { Some(cfg.max_sync_directory_depth.min(10_000) as usize) }
}

fn depth_exceeds(path: &Path, local_root: &Path, cfg: &SyncCfg, mapping: &Mapping) -> bool {
    let Some(lim) = depth_limit(cfg) else { return false };
    let Some(parts) = rel_parts(path, local_root) else { return true };
    match mapping {
        Mapping::AnchorAuto { .. } => match pick_anchor_auto(path, local_root, mapping) {
            None => true,
            Some((_d, _f, tail)) => tail.len() > lim,
        },
        Mapping::Anchor { anchor_name, .. } => match split_local_at_anchor(path, local_root, anchor_name) {
            None => true,
            Some((tail, _f)) => tail.len() > lim,
        },
        Mapping::Legacy { .. } => parts.len().saturating_sub(1) > lim,
    }
}

pub fn should_skip(path: &Path, local_root: &Path, cfg: &SyncCfg, mapping: &Mapping) -> bool {
    if matches!(mapping, Mapping::Anchor { .. } | Mapping::AnchorAuto { .. })
        && upload_path_parts_for_file(path, local_root, mapping).is_none()
    {
        return true;
    }
    if depth_exceeds(path, local_root, cfg, mapping) || should_skip_sync_scope(path, local_root, cfg) {
        return true;
    }
    let Some(parts) = rel_parts(path, local_root) else { return true };
    if parts.iter().any(|p| cfg.exclude_names.iter().any(|n| n == p)) {
        return true;
    }
    let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy().to_lowercase())).unwrap_or_default();
    cfg.exclude_extensions.iter().any(|e| !ext.is_empty() && ext == e.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anchor::Mapping;
    use std::path::PathBuf;

    fn legacy() -> Mapping {
        Mapping::Legacy { remote_root: "site".into() }
    }

    fn setup() -> (tempfile::TempDir, PathBuf) {
        let t = tempfile::tempdir().unwrap();
        let root = t.path().to_path_buf();
        std::fs::create_dir_all(root.join("a/b")).unwrap();
        std::fs::create_dir_all(root.join("node_modules")).unwrap();
        std::fs::create_dir_all(root.join("shop.example.com")).unwrap();
        for f in ["a/x.txt", "a/b/y.txt", "a/z.TMP", "node_modules/m.js", "shop.example.com/i.html"] {
            std::fs::write(root.join(f), "x").unwrap();
        }
        (t, root)
    }

    #[test]
    fn plain_file_is_synced() {
        let (_t, r) = setup();
        assert!(!should_skip(&r.join("a/x.txt"), &r, &SyncCfg::default(), &legacy()));
    }

    #[test]
    fn exclude_names_and_extensions() {
        let (_t, r) = setup();
        let mut c = SyncCfg::default();
        c.exclude_names = vec!["node_modules".into()];
        c.exclude_extensions = vec![".tmp".into()];
        assert!(should_skip(&r.join("node_modules/m.js"), &r, &c, &legacy()));
        assert!(should_skip(&r.join("a/z.TMP"), &r, &c, &legacy()));
        assert!(!should_skip(&r.join("a/x.txt"), &r, &c, &legacy()));
    }

    #[test]
    fn star_exclude_beats_mark_include() {
        let (_t, r) = setup();
        let mut c = SyncCfg::default();
        c.sync_star_exclude_rel_roots = vec!["a".into()];
        c.sync_mark_include_rel_roots = vec!["a/b".into()];
        assert!(should_skip_sync_scope(&r.join("a/b/y.txt"), &r, &c));
    }

    #[test]
    fn domain_scope_needs_domain_like_folder_unless_marked() {
        let (_t, r) = setup();
        let mut c = SyncCfg::default();
        c.sync_default_domain_scope = true;
        assert!(should_skip_sync_scope(&r.join("a/x.txt"), &r, &c));
        assert!(!should_skip_sync_scope(&r.join("shop.example.com/i.html"), &r, &c));
        c.sync_mark_include_rel_roots = vec!["a".into()];
        assert!(!should_skip_sync_scope(&r.join("a/x.txt"), &r, &c));
    }

    #[test]
    fn depth_limit_counts_directories() {
        let (_t, r) = setup();
        let mut c = SyncCfg::default();
        c.max_sync_directory_depth = 1;
        assert!(!should_skip(&r.join("a/x.txt"), &r, &c, &legacy()));
        assert!(should_skip(&r.join("a/b/y.txt"), &r, &c, &legacy()));
        c.max_sync_directory_depth = -1;
        assert!(!should_skip(&r.join("a/b/y.txt"), &r, &c, &legacy()));
    }

    #[test]
    fn outside_root_is_skipped() {
        let (_t, r) = setup();
        let other = tempfile::tempdir().unwrap();
        assert!(should_skip(&other.path().join("q.txt"), &r, &SyncCfg::default(), &legacy()));
    }
}
