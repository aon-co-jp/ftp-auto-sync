//! Ver3: サーバー → ローカルへの再帰ダウンロード(`v3_ftp_download.py` の移植)。
//! サーバー上にあるものだけ取得し、ローカルの余分なファイルは消さない。
use crate::config::Config;
use crate::ftpx::{self, Ftp};
use std::path::Path;

fn safe_name(n: &str) -> bool {
    !n.is_empty() && n != "." && n != ".." && !n.contains('/') && !n.contains('\\')
}

fn is_dir(ftp: &mut Ftp, name: &str) -> bool {
    if ftp.cwd(name).is_ok() {
        let _ = ftp.cdup();
        true
    } else {
        false
    }
}

fn entries(ftp: &mut Ftp) -> Vec<(String, bool)> {
    let raw = ftp.nlst(None).unwrap_or_default();
    let mut names: Vec<String> = raw
        .iter()
        .filter_map(|x| Path::new(x).file_name().map(|n| n.to_string_lossy().into_owned()))
        .filter(|n| safe_name(n))
        .collect();
    names.sort();
    names.dedup();
    names.into_iter().map(|n| { let d = is_dir(ftp, &n); (n, d) }).collect()
}

fn recurse(ftp: &mut Ftp, local: &Path) -> Result<(usize, usize), String> {
    std::fs::create_dir_all(local).map_err(|e| format!("{}: {e}", local.display()))?;
    let (mut files, mut dirs) = (0, 0);
    for (name, dir) in entries(ftp) {
        if dir {
            if ftp.cwd(&name).is_err() {
                log::warn!("フォルダに入れませんでした(スキップ): {name}");
                continue;
            }
            let (f, d) = recurse(ftp, &local.join(&name))?;
            files += f;
            dirs += d + 1;
            ftp.cdup().map_err(|e| format!("親ディレクトリへ戻れません: {e}"))?;
        } else {
            let dest = local.join(&name);
            let part = local.join(format!("{name}.part"));
            let res = (|| -> Result<(), String> {
                let buf = ftp
                    .retr(&name, |r| {
                        let mut b = Vec::new();
                        r.read_to_end(&mut b).map_err(suppaftp::FtpError::ConnectionError)?;
                        Ok(b)
                    })
                    .map_err(|e| e.to_string())?;
                std::fs::write(&part, &buf).map_err(|e| e.to_string())?;
                std::fs::rename(&part, &dest).map_err(|e| e.to_string())
            })();
            match res {
                Ok(()) => {
                    files += 1;
                    log::info!("GET {}", dest.display());
                }
                Err(e) => {
                    log::warn!("取得に失敗(スキップ): {} — {e}", dest.display());
                    let _ = std::fs::remove_file(&part);
                }
            }
        }
    }
    Ok((files, dirs))
}

/// 戻り値: (取得ファイル数, 作成したサブフォルダ数)
pub fn run(cfg: &Config) -> Result<(usize, usize), String> {
    let dest = cfg.sync.v3_reverse_local.trim();
    if dest.is_empty() {
        return Err("sync.v3_reverse_local(保存先)を設定してください".into());
    }
    let remote = if cfg.sync.v3_reverse_remote_override.trim().is_empty() {
        &cfg.sync.remote_root
    } else {
        &cfg.sync.v3_reverse_remote_override
    };
    let segs: Vec<String> = remote.replace('\\', "/").split('/').filter(|s| !s.is_empty()).map(String::from).collect();
    let mut ftp = ftpx::connect(&cfg.ftp)?;
    ftpx::cwd_create_chain(&mut ftp, &segs);
    let r = recurse(&mut ftp, Path::new(dest));
    let _ = ftp.quit();
    r
}
