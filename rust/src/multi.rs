//! マルチデプロイ(`multi_deploy.py` の移植)。最大 50 ターゲットへ、条件に合うファイルを
//! 書き換えたうえでアップロードする。AI による書き換えは未対応。
use crate::anchor::{upload_path_parts_for_file, Mapping};
use crate::config::{Config, DeployTarget, FtpCfg};
use crate::ftpx;
use crate::paths::rel_parts;
use std::path::Path;

pub const MAX_DEPLOY_TARGETS: usize = 50;

const DEFAULT_TEXT_EXT: &[&str] = &[
    ".html", ".htm", ".php", ".css", ".js", ".mjs", ".cjs", ".ts", ".tsx", ".jsx", ".txt", ".json", ".xml", ".md",
    ".env", ".vue", ".svelte", ".scss", ".less", ".yaml", ".yml",
];

/// `*` と `?` だけを扱う簡易 fnmatch(大文字小文字は区別しない: Windows 版 Python と同じ)。
fn glob_match(pat: &str, name: &str) -> bool {
    let p: Vec<char> = pat.to_lowercase().chars().collect();
    let n: Vec<char> = name.to_lowercase().chars().collect();
    fn go(p: &[char], n: &[char]) -> bool {
        match p.split_first() {
            None => n.is_empty(),
            Some(('*', rest)) => (0..=n.len()).any(|i| go(rest, &n[i..])),
            Some(('?', rest)) => !n.is_empty() && go(rest, &n[1..]),
            Some((c, rest)) => n.first() == Some(c) && go(rest, &n[1..]),
        }
    }
    go(&p, &n)
}

pub fn target_matches(t: &DeployTarget, rel_posix: &str, filename: &str) -> bool {
    if !t.enabled {
        return false;
    }
    let rel = rel_posix.replace('\\', "/");
    let sub = t.local_path_contains.trim();
    if !sub.is_empty() && !rel.to_lowercase().contains(&sub.to_lowercase()) {
        return false;
    }
    let pref = t.local_path_prefix.trim().replace('\\', "/");
    let pref = pref.trim_matches('/');
    if !pref.is_empty() {
        let r = rel.trim();
        if !(r == pref || r.starts_with(&format!("{pref}/"))) {
            return false;
        }
    }
    let globs = t.filename_glob.trim();
    if !globs.is_empty() && !globs.split(';').map(str::trim).filter(|g| !g.is_empty()).any(|g| glob_match(g, filename)) {
        return false;
    }
    true
}

pub fn merged_ftp_cfg(main: &FtpCfg, t: &DeployTarget) -> FtpCfg {
    if t.use_main_ftp {
        return main.clone();
    }
    let mut o = main.clone();
    if !t.host.trim().is_empty() {
        o.host = t.host.trim().to_string();
    }
    o.port = if t.port == 0 { 21 } else { t.port };
    if !t.username.trim().is_empty() {
        o.username = t.username.trim().to_string();
    }
    if !t.password.trim().is_empty() {
        o.password = Some(t.password.clone());
    }
    o.use_tls = t.use_tls;
    o.passive = t.passive;
    o
}

pub fn append_remote_segments(base: &[String], t: &DeployTarget) -> Vec<String> {
    let mut v = base.to_vec();
    v.extend(t.remote_append_path.replace('\\', "/").split('/').filter(|s| !s.is_empty()).map(String::from));
    v
}

fn should_rewrite_body(filename: &str, t: &DeployTarget) -> bool {
    let ext = Path::new(filename).extension().map(|e| format!(".{}", e.to_string_lossy().to_lowercase())).unwrap_or_default();
    let custom = t.rewrite_extensions.trim();
    if !custom.is_empty() {
        return custom
            .split(',')
            .map(|x| x.trim().to_lowercase())
            .filter(|x| !x.is_empty())
            .map(|x| if x.starts_with('.') { x } else { format!(".{x}") })
            .any(|x| x == ext);
    }
    DEFAULT_TEXT_EXT.contains(&ext.as_str())
}

/// ターゲットごとの置換を適用したバイト列。`find` は `a|b|c` の形で、各語を同じ置換後へ置き換える。
pub fn build_payload(local: &Path, t: &DeployTarget) -> Result<Vec<u8>, String> {
    let data = std::fs::read(local).map_err(|e| e.to_string())?;
    if t.rewrite_pairs.is_empty() || !should_rewrite_body(&local.file_name().unwrap_or_default().to_string_lossy(), t) {
        return Ok(data);
    }
    let Ok(mut text) = String::from_utf8(data.clone()) else {
        log::debug!("UTF-8 でないため書き換えスキップ: {}", local.display());
        return Ok(data);
    };
    for p in &t.rewrite_pairs {
        for seg in p.find.split('|').map(str::trim).filter(|s| !s.is_empty()) {
            text = text.replace(seg, &p.replace);
        }
    }
    Ok(text.into_bytes())
}

/// 戻り値: 1 件でも送れたら true。mode は `additional` か `targets_only`。
pub fn run(cfg: &Config, root: &Path, mapping: &Mapping, local: &Path, mode: &str) -> Result<bool, String> {
    let Some((base_dir, filename)) = upload_path_parts_for_file(local, root, mapping) else {
        return Err("マッピング対象外のためマルチデプロイできません。".into());
    };
    let rel = rel_parts(local, root).map(|p| p.join("/")).unwrap_or_else(|| filename.clone());
    let targets: Vec<&DeployTarget> = cfg.sync.deploy_targets.iter().take(MAX_DEPLOY_TARGETS).collect();
    let matching: Vec<&DeployTarget> = targets.into_iter().filter(|t| target_matches(t, &rel, &filename)).collect();
    let mut errors: Vec<String> = vec![];
    let mut ok = 0usize;

    let mut jobs: Vec<(String, FtpCfg, Vec<String>, Result<Vec<u8>, String>)> = vec![];
    if mode == "additional" {
        jobs.push(("既定FTP".into(), cfg.ftp.clone(), base_dir.clone(), std::fs::read(local).map_err(|e| e.to_string())));
    }
    for t in &matching {
        let label = if t.label.trim().is_empty() { "?" } else { t.label.trim() };
        jobs.push((label.into(), merged_ftp_cfg(&cfg.ftp, t), append_remote_segments(&base_dir, t), build_payload(local, t)));
    }
    for (label, ftp_cfg, dir, payload) in jobs {
        let r = payload.and_then(|payload| {
            let mut ftp = ftpx::connect(&ftp_cfg)?;
            let r = ftpx::upload_payload(&mut ftp, &dir, &filename, &payload, local, &cfg.sync);
            let _ = ftp.quit();
            r
        });
        match r {
            Ok(true) => {
                ok += 1;
                log::info!("マルチデプロイ成功: {label}");
            }
            Ok(false) => {}
            Err(e) => {
                log::warn!("マルチデプロイ失敗 ({label}): {e}");
                errors.push(format!("{label}: {e}"));
            }
        }
    }
    if mode == "targets_only" && matching.is_empty() {
        errors.push("条件に合うターゲットがありません(既定FTPにも送らない設定です)。".into());
    }
    if ok == 0 && !errors.is_empty() {
        return Err(errors.join(" / "));
    }
    Ok(ok > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::RewritePair;

    fn t() -> DeployTarget {
        DeployTarget { enabled: true, ..Default::default() }
    }

    #[test]
    fn glob_works() {
        assert!(glob_match("*.HTML", "a.html"));
        assert!(glob_match("a?.js", "ab.js"));
        assert!(!glob_match("*.css", "a.js"));
    }

    #[test]
    fn matching_rules() {
        let mut x = t();
        assert!(target_matches(&x, "a/b.txt", "b.txt"));
        x.local_path_contains = "SHOP".into();
        assert!(!target_matches(&x, "a/b.txt", "b.txt"));
        assert!(target_matches(&x, "a/shop/b.txt", "b.txt"));
        x.local_path_contains.clear();
        x.local_path_prefix = "a".into();
        assert!(target_matches(&x, "a/b.txt", "b.txt"));
        assert!(!target_matches(&x, "ab/b.txt", "b.txt"));
        x.filename_glob = "*.css; *.js".into();
        assert!(!target_matches(&x, "a/b.txt", "b.txt"));
        assert!(target_matches(&x, "a/b.js", "b.js"));
        x.enabled = false;
        assert!(!target_matches(&x, "a/b.js", "b.js"));
    }

    #[test]
    fn rewrite_pairs_replace_each_alternative() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("p.html");
        std::fs::write(&f, "foo bar baz").unwrap();
        let mut x = t();
        x.rewrite_pairs = vec![RewritePair { find: "foo|bar".into(), replace: "X".into() }];
        assert_eq!(build_payload(&f, &x).unwrap(), b"X X baz");
        let g = d.path().join("p.bin");
        std::fs::write(&g, "foo").unwrap();
        assert_eq!(build_payload(&g, &x).unwrap(), b"foo"); // 拡張子が対象外
        x.rewrite_extensions = "bin".into();
        assert_eq!(build_payload(&g, &x).unwrap(), b"X");
    }

    #[test]
    fn append_and_merge() {
        let mut x = t();
        x.remote_append_path = "/m/n/".into();
        assert_eq!(append_remote_segments(&["s".into()], &x), vec!["s", "m", "n"]);
        x.use_main_ftp = false;
        x.host = "h".into();
        x.port = 2121;
        let m = merged_ftp_cfg(&FtpCfg::default(), &x);
        assert_eq!((m.host.as_str(), m.port), ("h", 2121));
    }
}
