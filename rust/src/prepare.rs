//! 同期マッピングの準備と確認(`anchor_sync.prepare_anchor_sync_or_legacy` の移植。AI による確認文の言い換えは未対応)。
use crate::anchor::*;
use crate::config::Config;
use crate::ftpx;

fn segs(s: &str) -> Vec<String> {
    s.trim().replace('\\', "/").trim_matches('/').split('/').filter(|x| !x.is_empty()).map(String::from).collect()
}

/// 表示・署名用の素のパス(Windows の `\\?\` を外す)。
fn plain(p: &std::path::Path) -> String {
    let s = p.to_string_lossy().into_owned();
    s.strip_prefix(r"\\?\").map(String::from).unwrap_or(s)
}

fn auto_summary(local_root: &str, remote_root: &str, max_depth: usize, total: usize, idx: &Index) -> String {
    let mut l = vec![
        "【同期マッピングの確認(自動・同名フォルダ照合)】".to_string(),
        format!("ローカル監視ルート: {local_root}"),
        format!("FTP リモート先頭: {}", if remote_root.is_empty() { "(ルート)" } else { remote_root }),
        format!("サーバー側の探索深さ: 先頭から最大 {max_depth} 階層"),
        format!("サーバー上で見つかったディレクトリ数: {total}"),
        format!("フォルダ名の種類(索引): {}", idx.len()),
        String::new(),
        "ローカルのパスに含まれるフォルダ名のうち、上記の範囲でサーバーにも存在する名前と突き合わせ、".into(),
        "階層が数段ずれていても最短のリモートパスへ UPLOAD します(同名が複数ある場合は浅いパスを優先)。".into(),
        String::new(),
        "検出されたフォルダ名の例(先頭24件):".into(),
    ];
    for k in idx.keys().take(24) {
        l.push(format!("  - {k}"));
    }
    if idx.len() > 24 {
        l.push(format!("  … 他 {} 件", idx.len() - 24));
    }
    l.push(String::new());
    l.push("この内容で同期してよいですか?".into());
    l.join("\n")
}

fn anchor_summary(local_root: &str, remote_root: &str, anchor: &str, chosen: &[String], cands: &[Vec<String>]) -> String {
    let mut l = vec![
        "【同期マッピングの確認】".to_string(),
        format!("ローカル監視ルート: {local_root}"),
        format!("FTP リモート先頭: {remote_root}"),
        format!("アンカーフォルダ名: {anchor}"),
        format!("サーバー上で採用するパス(先頭からの相対): {}", if chosen.is_empty() { "(直下)".into() } else { chosen.join("/") }),
        String::new(),
        "サーバー上の同名フォルダ候補:".into(),
    ];
    let mut c = cands.to_vec();
    c.sort_by(|a, b| (a.len(), a.join("/")).cmp(&(b.len(), b.join("/"))));
    for x in c {
        l.push(format!("  - {}", x.join("/")));
    }
    l.push(String::new());
    l.push("ローカルでは、この名前のフォルダより下だけを上記リモート側に載せます。".into());
    l.push("階層のずれは設定の探索深さの範囲で吸収しています。".into());
    l.push("この内容で同期してよいですか?".into());
    l.join("\n")
}

/// Ok(Some(mapping)) = 採用、Ok(None) = ユーザーがキャンセル。
pub fn prepare(cfg: &Config, ask: &dyn Fn(&str) -> bool) -> Result<Option<Mapping>, String> {
    let sync = &cfg.sync;
    let remote_root = sync.remote_root.trim().replace('\\', "/").trim_matches('/').to_string();
    let remote_segs = segs(&remote_root);
    if !sync.use_anchor_sync {
        return Ok(Some(Mapping::Legacy { remote_root }));
    }
    let local_root = std::fs::canonicalize(&sync.local_root).map_err(|e| format!("local_root: {e}"))?;
    let lr = plain(&local_root);
    let max_depth = sync.max_anchor_search_depth.clamp(0, 128) as usize;
    let auto = sync.anchor_auto_match || sync.ai_anchor_sync;
    let anchor = sync.anchor_folder_name.trim().to_string();

    if auto {
        let mut ftp = ftpx::connect(&cfg.ftp)?;
        let all = enumerate_remote_dirs(&mut ftp, &remote_segs, max_depth);
        let _ = ftp.quit();
        let index = build_index(&all);
        if index.is_empty() {
            return Err(format!(
                "サーバー上の「{}」から {max_depth} 階層以内にディレクトリが見つかりませんでした。リモート先頭パス・接続・探索深さを確認してください。",
                if remote_root.is_empty() { "(ルート)" } else { &remote_root }
            ));
        }
        let sig = index_signature(&index);
        let prof = profile_key(&lr, &remote_root, "__auto__", None);
        let mk = || Mapping::AnchorAuto {
            remote_root_segments: remote_segs.clone(),
            index: index.clone(),
            ai_anchor_sync: sync.ai_anchor_sync,
            delta: sync.delta_folder_mappings.clone(),
        };
        if is_approved(&prof, &sig) {
            log::info!("自動同名フォルダ照合は前回承認済みのため確認を省略します。");
            return Ok(Some(mk()));
        }
        if !ask(&auto_summary(&lr, &remote_root, max_depth, all.len(), &index)) {
            return Ok(None);
        }
        record_approval(&prof, &sig)?;
        return Ok(Some(mk()));
    }

    if anchor.is_empty() {
        return Ok(Some(Mapping::Legacy { remote_root }));
    }
    let mut ftp = ftpx::connect(&cfg.ftp)?;
    let cands = discover_anchor_paths(&mut ftp, &remote_segs, &anchor, max_depth);
    let _ = ftp.quit();
    if cands.is_empty() {
        return Err(format!(
            "サーバー上の「{}」から {max_depth} 階層以内にフォルダ「{anchor}」が見つかりませんでした。",
            if remote_root.is_empty() { "(ルート)" } else { &remote_root }
        ));
    }
    let chosen = choose_shortest(&cands).ok_or("候補がありません")?;
    let sig = situation_signature(&lr, &remote_root, &anchor, &chosen, &cands);
    let prof = profile_key(&lr, &remote_root, &anchor, None);
    let mk = Mapping::Anchor { anchor_name: anchor.clone(), remote_root_segments: remote_segs, anchor_rel: chosen.clone() };
    if is_approved(&prof, &sig) {
        log::info!("同期マッピングは前回承認済みのため確認を省略します。");
        return Ok(Some(mk));
    }
    if !ask(&anchor_summary(&lr, &remote_root, &anchor, &chosen, &cands)) {
        return Ok(None);
    }
    record_approval(&prof, &sig)?;
    Ok(Some(mk))
}
