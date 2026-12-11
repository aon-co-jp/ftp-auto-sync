//! FTP 接続とアップロード(`ftp_util.py`・`ftp_mtime.py`・`ftp_watcher.upload_file` の移植)。
use crate::anchor::{upload_path_parts_for_file, Mapping};
use crate::config::{FtpCfg, SyncCfg};
use chrono::{Local, NaiveDateTime};
use std::path::Path;
use std::sync::Arc;
use std::time::UNIX_EPOCH;
use suppaftp::{FtpError, Mode, RustlsConnector, RustlsFtpStream, Status};

/// 平文・FTPS のどちらも同じ型で扱う。
pub type Ftp = RustlsFtpStream;

fn env_or(cfg_val: &Option<String>, env_name: &Option<String>, default_env: &str) -> String {
    if let Some(v) = cfg_val {
        if !v.trim().is_empty() {
            return v.clone();
        }
    }
    let key = env_name.clone().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| default_env.to_string());
    std::env::var(key).unwrap_or_default()
}

fn is_anonymous(user: &str) -> bool {
    matches!(user.trim().to_lowercase().as_str(), "anonymous" | "ftp")
}

fn login_error(raw: &str, auth_key_env: &str) -> String {
    let low = raw.to_lowercase();
    if raw.contains("332") || low.contains("need account") {
        format!("追加の認証(認証キー / ACCT)が必要です。接続設定の「認証キー」に入力するか、環境変数 {auth_key_env} に設定してください。\nサーバー応答: {raw}")
    } else if raw.contains("530") || low.contains("not logged in") || low.contains("authentication") || low.contains("incorrect") {
        format!("FTP のログインに失敗しました。ユーザー名またはパスワードが間違っている可能性があります。\nサーバー応答: {raw}")
    } else {
        format!("FTP ログインが拒否されました: {raw}")
    }
}

fn tls_connector() -> RustlsConnector {
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let cfg = rustls::ClientConfig::builder().with_root_certificates(roots).with_no_client_auth();
    RustlsConnector::from(Arc::new(cfg))
}

/// 接続してログインする。失敗時はユーザー向けの日本語メッセージ。
pub fn connect(cfg: &FtpCfg) -> Result<Ftp, String> {
    let host = cfg.host.trim();
    if host.is_empty() {
        return Err("FTP ホストが空です。".into());
    }
    let user = cfg.username.trim().to_string();
    let password = env_or(&cfg.password, &cfg.password_env, "FTP_PASSWORD");
    let auth_key_env = cfg.auth_key_env.clone().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "FTP_AUTH_KEY".into());
    let auth_key = env_or(&cfg.auth_key, &cfg.auth_key_env, "FTP_AUTH_KEY");
    if password.is_empty() && !is_anonymous(&user) {
        let k = cfg.password_env.clone().unwrap_or_else(|| "FTP_PASSWORD".into());
        return Err(format!("FTP パスワードがありません。パスワード欄に入力するか、環境変数 {k} を設定してください。"));
    }
    let addr = format!("{host}:{}", cfg.port);
    let mut ftp = Ftp::connect(&addr).map_err(|e| {
        format!("サーバー「{host}」に接続できませんでした(ホスト名の誤り・ネットワーク・ファイアウォール等を確認してください)。\n詳細: {e}")
    })?;
    if cfg.use_tls {
        ftp = ftp
            .into_secure(tls_connector(), host)
            .map_err(|e| format!("FTPS の保護データチャネルの有効化に失敗しました。TLS の設定を確認してください。\n詳細: {e}"))?;
    }
    let login = if auth_key.trim().is_empty() {
        ftp.login(user.as_str(), password.as_str())
    } else {
        login_with_acct(&mut ftp, &user, &password, auth_key.trim())
    };
    login.map_err(|e| login_error(&e.to_string(), &auth_key_env))?;
    ftp.set_mode(if cfg.passive { Mode::Passive } else { Mode::Active });
    Ok(ftp)
}

fn login_with_acct(ftp: &mut Ftp, user: &str, pass: &str, acct: &str) -> Result<(), FtpError> {
    let ok = [Status::NeedPassword, Status::LoggedIn, Status::LoginNeedAccount];
    let r = ftp.custom_command(format!("USER {user}"), &ok)?;
    if r.status == Status::LoggedIn {
        return Ok(());
    }
    let r = ftp.custom_command(format!("PASS {pass}"), &ok)?;
    if r.status == Status::LoggedIn {
        return Ok(());
    }
    ftp.custom_command(format!("ACCT {acct}"), &[Status::LoggedIn, Status::CommandNotImplemented]).map(|_| ())
}

/// 接続テスト(NOOP)。
pub fn test_login(cfg: &FtpCfg) -> Result<(), String> {
    let mut f = connect(cfg)?;
    f.noop().map_err(|e| e.to_string())?;
    let _ = f.quit();
    Ok(())
}

pub fn cwd_create_chain(ftp: &mut Ftp, segments: &[String]) {
    for name in segments.iter().filter(|s| !s.is_empty()) {
        if ftp.cwd(name).is_err() {
            let _ = ftp.mkdir(name);
            let _ = ftp.cwd(name);
        }
    }
}

fn remote_exists(ftp: &mut Ftp, name: &str) -> bool {
    if ftp.size(name).is_ok() {
        return true;
    }
    match ftp.nlst(None) {
        Ok(l) => l.iter().any(|x| x == name || Path::new(x).file_name().map(|n| n == name).unwrap_or(false)),
        Err(_) => false,
    }
}

/// `MDTM` を UTC epoch 秒で。無い・失敗は None。
pub fn mdtm_unix(ftp: &mut Ftp, name: &str) -> Option<f64> {
    let r = ftp.custom_command(format!("MDTM {name}"), &[Status::File]).ok()?;
    let body = String::from_utf8_lossy(&r.body).to_string();
    let digits: String = body.trim().trim_start_matches("213").trim().chars().take(14).collect();
    let dt = NaiveDateTime::parse_from_str(&digits, "%Y%m%d%H%M%S").ok()?;
    Some(dt.and_utc().timestamp() as f64)
}

fn local_mtime(p: &Path) -> Option<f64> {
    let m = std::fs::metadata(p).ok()?.modified().ok()?;
    Some(m.duration_since(UNIX_EPOCH).ok()?.as_secs_f64())
}

/// only_upload_if_local_newer が真のとき、ローカルがリモートより明らかに新しい場合だけ true。
pub fn should_upload_local_newer(ftp: &mut Ftp, name: &str, local: &Path, cfg: &SyncCfg) -> bool {
    if !cfg.only_upload_if_local_newer {
        return true;
    }
    let Some(lt) = local_mtime(local) else { return false };
    let Some(rt) = mdtm_unix(ftp, name) else { return true };
    if lt > rt + cfg.upload_time_skew_seconds {
        return true;
    }
    log::info!("SKIP UPLOAD(サーバー上の方が新しいか同時刻): {} local={lt} remote_utc={rt}", local.display());
    false
}

fn archive_previous(ftp: &mut Ftp, filename: &str) -> Result<(), FtpError> {
    if !remote_exists(ftp, filename) {
        return Ok(());
    }
    let p = Path::new(filename);
    let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let suff = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let stamp = Local::now().format("%Y-%m-%d-%H%M").to_string();
    let mut candidate = format!("{stem}-{stamp}{suff}");
    let mut seq = 0;
    while remote_exists(ftp, &candidate) {
        seq += 1;
        candidate = format!("{stem}-{stamp}-{seq}{suff}");
    }
    ftp.rename(filename, &candidate)?;
    log::info!("リモートの旧版を退避: {filename} -> {candidate}");
    Ok(())
}

/// 1 ファイルをアップロードする。アップロードしたら true、対象外・スキップは false。
pub fn upload_file(ftp: &mut Ftp, local: &Path, root: &Path, mapping: &Mapping, cfg: &SyncCfg) -> Result<bool, String> {
    let Some((dir_parts, filename)) = upload_path_parts_for_file(local, root, mapping) else {
        log::debug!("アップロード対象外(アンカー外など): {}", local.display());
        return Ok(false);
    };
    let payload = std::fs::read(local).map_err(|e| e.to_string())?;
    upload_payload(ftp, &dir_parts, &filename, &payload, local, cfg)
}

/// 中身(バイト列)を dir_parts/filename へ送る。新しさ条件・旧版の退避は `upload_file` と同じ。
pub fn upload_payload(ftp: &mut Ftp, dir_parts: &[String], filename: &str, payload: &[u8], local: &Path, cfg: &SyncCfg) -> Result<bool, String> {
    let start = ftp.pwd().map_err(|e| e.to_string())?;
    let result = (|| -> Result<bool, String> {
        cwd_create_chain(ftp, dir_parts);
        if !should_upload_local_newer(ftp, filename, local, cfg) {
            return Ok(false);
        }
        if cfg.backup_remote_previous {
            if let Err(e) = archive_previous(ftp, filename) {
                log::warn!("リモート旧版の退避に失敗しました(そのまま上書きを試みます): {filename}: {e}");
            }
        }
        let remote_display = dir_parts.iter().map(String::as_str).chain([filename]).collect::<Vec<_>>().join("/");
        log::info!("UPLOAD {} -> {remote_display}", local.display());
        ftp.put_file(filename, &mut std::io::Cursor::new(payload)).map_err(|e| e.to_string())?;
        Ok(true)
    })();
    let _ = ftp.cwd(&start);
    result
}
