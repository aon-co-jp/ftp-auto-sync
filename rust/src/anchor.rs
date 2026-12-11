//! アンカー同期(`anchor_sync.py` の移植)。ローカルとリモートの階層をフォルダ名で揃える。
use crate::config::DeltaMapping;
use crate::ftpx::cwd_create_chain;
use crate::paths::{app_data_dir, rel_parts};
use crate::pyjson::{dumps, sha256_hex, J};
use std::collections::BTreeMap;
use std::path::Path;
use crate::ftpx::Ftp as FtpStream;

pub type Index = BTreeMap<String, Vec<Vec<String>>>;

#[derive(Debug, Clone)]
pub enum Mapping {
    Legacy { remote_root: String },
    AnchorAuto {
        remote_root_segments: Vec<String>,
        index: Index,
        ai_anchor_sync: bool,
        delta: Vec<DeltaMapping>,
    },
    Anchor { anchor_name: String, remote_root_segments: Vec<String>, anchor_rel: Vec<String> },
}

pub fn choose_shortest(c: &[Vec<String>]) -> Option<Vec<String>> {
    let mut v: Vec<&Vec<String>> = c.iter().collect();
    v.sort_by(|a, b| (a.len(), a.join("/")).cmp(&(b.len(), b.join("/"))));
    v.first().map(|x| (*x).clone())
}

fn lookup_keys(seg: &str, delta: &[DeltaMapping]) -> Vec<String> {
    let s0 = seg.trim().to_lowercase();
    let mut keys = vec![s0.clone()];
    for dm in delta {
        if dm.local_segment.trim().to_lowercase() != s0 {
            continue;
        }
        for n in &dm.remote_folder_names {
            let t = n.trim().to_lowercase();
            if !t.is_empty() && !keys.contains(&t) {
                keys.push(t);
            }
        }
    }
    keys
}

/// ローカルで anchor より下のディレクトリ列とファイル名。見つからなければ None。
pub fn split_local_at_anchor(file: &Path, root: &Path, anchor: &str) -> Option<(Vec<String>, String)> {
    let a = anchor.trim().to_lowercase();
    let parts = rel_parts(file, root)?;
    let idx = parts.iter().position(|p| p.to_lowercase() == a)?;
    let fname = parts.last()?.clone();
    let mid = if idx + 1 < parts.len() { parts[idx + 1..parts.len() - 1].to_vec() } else { vec![] };
    Some((mid, fname))
}

/// 戻り値: (cwd するディレクトリ列, ファイル名, 同期点より下のローカル subdir 列)
pub fn pick_anchor_auto(file: &Path, root: &Path, mapping: &Mapping) -> Option<(Vec<String>, String, Vec<String>)> {
    let Mapping::AnchorAuto { remote_root_segments, index, ai_anchor_sync, delta } = mapping else {
        return None;
    };
    let parts = rel_parts(file, root)?;
    let fname = parts.last()?.clone();
    let dir_parts: Vec<String> = parts[..parts.len() - 1].to_vec();
    for j in (0..dir_parts.len()).rev() {
        let seg = &dir_parts[j];
        if *ai_anchor_sync && seg.contains('.') {
            continue;
        }
        let tail = dir_parts[j + 1..].to_vec();
        let mut cands: Vec<Vec<String>> = vec![];
        for k in lookup_keys(seg, delta) {
            if let Some(v) = index.get(&k) {
                cands.extend(v.iter().cloned());
            }
        }
        if cands.is_empty() {
            continue;
        }
        let chosen = choose_shortest(&cands)?;
        let mut full = remote_root_segments.clone();
        full.extend(chosen);
        full.extend(tail.clone());
        return Some((full, fname, tail));
    }
    let mut full = remote_root_segments.clone();
    full.extend(dir_parts.clone());
    Some((full, fname, dir_parts))
}

/// STOR 用: (cwd 用ディレクトリ列(ホームからフルパス), ファイル名)
pub fn upload_path_parts_for_file(file: &Path, root: &Path, mapping: &Mapping) -> Option<(Vec<String>, String)> {
    match mapping {
        Mapping::Legacy { remote_root } => {
            let rel = rel_parts(file, root)?;
            let mut parts: Vec<String> = remote_root
                .trim()
                .replace('\\', "/")
                .trim_matches('/')
                .split('/')
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect();
            parts.extend(rel);
            let f = parts.pop()?;
            Some((parts, f))
        }
        Mapping::AnchorAuto { .. } => pick_anchor_auto(file, root, mapping).map(|(d, f, _)| (d, f)),
        Mapping::Anchor { anchor_name, remote_root_segments, anchor_rel } => {
            let (tail, f) = split_local_at_anchor(file, root, anchor_name)?;
            let mut d = remote_root_segments.clone();
            d.extend(anchor_rel.clone());
            d.extend(tail);
            Some((d, f))
        }
    }
}

fn list_children(ftp: &mut FtpStream) -> Vec<String> {
    let raw = ftp.nlst(None).unwrap_or_default();
    let mut names: Vec<String> = raw
        .iter()
        .filter_map(|x| Path::new(x.trim_end_matches('/')).file_name().map(|n| n.to_string_lossy().into_owned()))
        .filter(|n| !n.is_empty() && n != "." && n != "..")
        .collect();
    names.sort();
    names.dedup();
    names
}

fn is_dir(ftp: &mut FtpStream, name: &str) -> bool {
    if ftp.cwd(name).is_ok() {
        let _ = ftp.cwd("..");
        true
    } else {
        false
    }
}

fn walk(ftp: &mut FtpStream, rel: &[String], depth: usize, max: usize, found: &mut Vec<Vec<String>>) {
    if depth > max {
        return;
    }
    for child in list_children(ftp) {
        if !is_dir(ftp, &child) {
            continue;
        }
        let mut here = rel.to_vec();
        here.push(child.clone());
        found.push(here.clone());
        if depth >= max {
            continue;
        }
        if ftp.cwd(&child).is_ok() {
            walk(ftp, &here, depth + 1, max, found);
            let _ = ftp.cwd("..");
        }
    }
}

/// remote_root 直下から最大 max_depth 階層まで、見つかった各ディレクトリの相対セグメント列を列挙。
pub fn enumerate_remote_dirs(ftp: &mut FtpStream, root: &[String], max_depth: usize) -> Vec<Vec<String>> {
    let saved = ftp.pwd().unwrap_or_else(|_| "/".into());
    let mut found = vec![];
    cwd_create_chain(ftp, root);
    walk(ftp, &[], 0, max_depth, &mut found);
    let _ = ftp.cwd(&saved);
    found
}

/// フォルダ名(小文字)→ その名前で終わるリモート相対パス。
pub fn build_index(paths: &[Vec<String>]) -> Index {
    let mut idx = Index::new();
    for p in paths {
        if let Some(last) = p.last() {
            idx.entry(last.to_lowercase()).or_default().push(p.clone());
        }
    }
    idx
}

pub fn index_signature(idx: &Index) -> String {
    let mut o = BTreeMap::new();
    for (k, v) in idx {
        let mut s: Vec<String> = v.iter().map(|x| x.join("/")).collect();
        s.sort();
        o.insert(k.clone(), J::L(s.into_iter().map(J::S).collect()));
    }
    sha256_hex(&dumps(&J::O(o)))
}

pub fn discover_anchor_paths(ftp: &mut FtpStream, root: &[String], anchor: &str, max_depth: usize) -> Vec<Vec<String>> {
    let a = anchor.trim().to_lowercase();
    enumerate_remote_dirs(ftp, root, max_depth)
        .into_iter()
        .filter(|p| p.last().map(|l| l.to_lowercase() == a).unwrap_or(false))
        .collect()
}

pub fn profile_key(local_root: &str, remote_root: &str, anchor: &str, pid: Option<i64>) -> String {
    let mut o = BTreeMap::new();
    o.insert("an".to_string(), J::S(anchor.to_lowercase()));
    o.insert("lr".to_string(), J::S(local_root.to_string()));
    o.insert("rr".to_string(), J::S(remote_root.to_string()));
    if let Some(p) = pid {
        o.insert("pid".to_string(), J::I(p));
    }
    sha256_hex(&dumps(&J::O(o)))
}

pub fn situation_signature(local_root: &str, remote_root: &str, anchor: &str, chosen: &[String], cands: &[Vec<String>]) -> String {
    let mut c: Vec<String> = cands.iter().map(|x| x.join("/")).collect();
    c.sort();
    let mut o = BTreeMap::new();
    o.insert("anchor".to_string(), J::S(anchor.to_lowercase()));
    o.insert("candidates".to_string(), J::L(c.into_iter().map(J::S).collect()));
    o.insert("chosen".to_string(), J::S(chosen.join("/")));
    o.insert("lr".to_string(), J::S(local_root.to_string()));
    o.insert("rr".to_string(), J::S(remote_root.trim().replace('\\', "/")));
    sha256_hex(&dumps(&J::O(o)))
}

fn approvals_path() -> std::path::PathBuf {
    let d = app_data_dir();
    let _ = std::fs::create_dir_all(&d);
    d.join("anchor_sync_approvals.json")
}

fn load_approvals() -> serde_json::Value {
    std::fs::read_to_string(approvals_path())
        .ok()
        .and_then(|t| rjson::from_str_secure::<serde_json::Value>(&t, &rjson::Limits::default()).ok())
        .unwrap_or_else(|| serde_json::json!({"version": 1, "profiles": {}}))
}

pub fn is_approved(profile: &str, sig: &str) -> bool {
    load_approvals()["profiles"][profile]["situation_sig"].as_str() == Some(sig)
}

pub fn record_approval(profile: &str, sig: &str) -> Result<(), String> {
    let mut d = load_approvals();
    if !d["profiles"].is_object() {
        d["profiles"] = serde_json::json!({});
    }
    d["profiles"][profile] = serde_json::json!({ "situation_sig": sig });
    let tmp = approvals_path().with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&d).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, approvals_path()).map_err(|e| e.to_string())
}
