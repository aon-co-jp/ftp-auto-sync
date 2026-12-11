//! 実際の FTP サーバー(libunftp)に対する通し試験。ビルドした実行ファイルを `--once` で呼ぶ。
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

fn start_server(root: PathBuf) -> u16 {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async move {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let port = l.local_addr().unwrap().port();
            drop(l);
            let server = libunftp::ServerBuilder::new(Box::new(move || unftp_sbe_fs::Filesystem::new(root.clone()).unwrap()))
                .greeting("test")
                .passive_ports(50000..=51000)
                .build()
                .unwrap();
            tx.send(port).unwrap();
            let _ = server.listen(format!("127.0.0.1:{port}")).await;
        });
    });
    let port = rx.recv_timeout(Duration::from_secs(20)).unwrap();
    std::thread::sleep(Duration::from_millis(600));
    port
}

fn write_cfg(dir: &Path, port: u16, local: &Path, sync: &str) -> PathBuf {
    let p = dir.join("config.json");
    let text = format!(
        r#"{{"ftp":{{"host":"127.0.0.1","port":{port},"username":"anonymous","password":"","passive":true,"timeout":20}},
"sync":{{"local_root":{lr},{sync}}}}}"#,
        lr = serde_json::to_string(&local.to_string_lossy()).unwrap(),
    );
    fs::write(&p, text).unwrap();
    p
}

fn run(cfg: &Path, file: &Path, data_dir: &Path) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_ftp-auto-sync"))
        .args(["-c", cfg.to_str().unwrap(), "--assume-yes", "--once", file.to_str().unwrap()])
        .env("FTP_AUTOSYNC_DATA_DIR", data_dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

#[test]
fn legacy_upload_backup_and_skip() {
    let t = tempfile::tempdir().unwrap();
    let srv = t.path().join("srv");
    let local = t.path().join("local");
    let data = t.path().join("data");
    fs::create_dir_all(srv.join("site")).unwrap();
    fs::create_dir_all(local.join("x")).unwrap();
    let port = start_server(srv.clone());
    let f = local.join("x").join("a.txt");
    fs::write(&f, "v1").unwrap();
    let cfg = write_cfg(t.path(), port, &local, r#""remote_root":"site","upload_time_skew_seconds":0"#);

    // 初回: アップロードされ、リモートの階層が作られる
    assert_eq!(run(&cfg, &f, &data), "uploaded");
    assert_eq!(fs::read_to_string(srv.join("site/x/a.txt")).unwrap(), "v1");

    // サーバー上の方が新しい(同内容・同時刻以降)ならスキップ
    assert_eq!(run(&cfg, &f, &data), "skipped");

    // ローカルを新しくすると、旧版が名前-日付.拡張子へ退避され、新版が上書きされる
    std::thread::sleep(Duration::from_millis(1500));
    let newer = std::time::SystemTime::now() + Duration::from_secs(30);
    fs::write(&f, "v2").unwrap();
    fs::OpenOptions::new().write(true).open(&f).unwrap().set_modified(newer).unwrap();
    assert_eq!(run(&cfg, &f, &data), "uploaded");
    assert_eq!(fs::read_to_string(srv.join("site/x/a.txt")).unwrap(), "v2");
    let list = names(&srv.join("site/x"));
    assert_eq!(list.len(), 2, "{list:?}");
    let backup = list.iter().find(|n| n.as_str() != "a.txt").unwrap();
    assert!(backup.starts_with("a-") && backup.ends_with(".txt"), "{backup}");
    assert_eq!(fs::read_to_string(srv.join("site/x").join(backup)).unwrap(), "v1");
}

#[test]
fn anchor_auto_matches_same_name_folder_with_shifted_depth() {
    let t = tempfile::tempdir().unwrap();
    let srv = t.path().join("srv");
    let local = t.path().join("local");
    let data = t.path().join("data");
    // サーバー側: public_html/sites/auto/ (ローカルより数段深い)
    fs::create_dir_all(srv.join("public_html/sites/auto")).unwrap();
    fs::create_dir_all(local.join("proj/auto/sub")).unwrap();
    let port = start_server(srv.clone());
    let f = local.join("proj/auto/sub/p.txt");
    fs::write(&f, "hello").unwrap();
    let cfg = write_cfg(
        t.path(),
        port,
        &local,
        r#""remote_root":"public_html","use_anchor_sync":true,"anchor_auto_match":true,"max_anchor_search_depth":6,"upload_time_skew_seconds":0"#,
    );
    assert_eq!(run(&cfg, &f, &data), "uploaded");
    assert_eq!(fs::read_to_string(srv.join("public_html/sites/auto/sub/p.txt")).unwrap(), "hello");
    // 承認が記録され、2 回目は確認なしで通る
    let appr = fs::read_to_string(data.join("anchor_sync_approvals.json")).unwrap();
    assert!(appr.contains("situation_sig"));
}

#[test]
fn reverse_download_copies_server_tree_and_keeps_local_extras() {
    let t = tempfile::tempdir().unwrap();
    let srv = t.path().join("srv");
    let local = t.path().join("local");
    let dest = t.path().join("dl");
    let data = t.path().join("data");
    fs::create_dir_all(srv.join("site/sub/deep")).unwrap();
    fs::create_dir_all(&local).unwrap();
    fs::create_dir_all(&dest).unwrap();
    fs::write(srv.join("site/a.txt"), "A").unwrap();
    fs::write(srv.join("site/sub/b.txt"), "B").unwrap();
    fs::write(srv.join("site/sub/deep/c.txt"), "C").unwrap();
    fs::write(dest.join("extra.txt"), "keep").unwrap();
    let port = start_server(srv.clone());
    let sync = format!(
        r#""remote_root":"site","v3_reverse_local":{}"#,
        serde_json::to_string(&dest.to_string_lossy()).unwrap()
    );
    let cfg = write_cfg(t.path(), port, &local, &sync);
    let out = Command::new(env!("CARGO_BIN_EXE_ftp-auto-sync"))
        .args(["-c", cfg.to_str().unwrap(), "--download"])
        .env("FTP_AUTOSYNC_DATA_DIR", &data)
        .output()
        .unwrap();
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("files=3 dirs=2"), "{}", String::from_utf8_lossy(&out.stdout));
    assert_eq!(fs::read_to_string(dest.join("a.txt")).unwrap(), "A");
    assert_eq!(fs::read_to_string(dest.join("sub/b.txt")).unwrap(), "B");
    assert_eq!(fs::read_to_string(dest.join("sub/deep/c.txt")).unwrap(), "C");
    assert_eq!(fs::read_to_string(dest.join("extra.txt")).unwrap(), "keep");
}

#[test]
fn multi_deploy_additional_rewrites_for_matching_target() {
    let t = tempfile::tempdir().unwrap();
    let srv = t.path().join("srv");
    let local = t.path().join("local");
    let data = t.path().join("data");
    fs::create_dir_all(srv.join("site")).unwrap();
    fs::create_dir_all(local.join("x")).unwrap();
    let port = start_server(srv.clone());
    let f = local.join("x").join("a.html");
    fs::write(&f, "host=old.example").unwrap();
    let sync = r#""remote_root":"site","upload_time_skew_seconds":0,"multi_deploy_mode":"additional",
"deploy_targets":[
 {"enabled":true,"label":"mirror","remote_append_path":"mirror","filename_glob":"*.html",
  "rewrite_pairs":[{"find":"old.example","replace":"new.example"}]},
 {"enabled":true,"label":"css only","remote_append_path":"css","filename_glob":"*.css"}]"#;
    let cfg = write_cfg(t.path(), port, &local, sync);
    assert_eq!(run(&cfg, &f, &data), "uploaded");
    assert_eq!(fs::read_to_string(srv.join("site/x/a.html")).unwrap(), "host=old.example");
    assert_eq!(fs::read_to_string(srv.join("site/x/mirror/a.html")).unwrap(), "host=new.example");
    assert!(!srv.join("site/x/css").exists());
}

#[test]
fn multi_deploy_targets_only_skips_default_ftp() {
    let t = tempfile::tempdir().unwrap();
    let srv = t.path().join("srv");
    let local = t.path().join("local");
    let data = t.path().join("data");
    fs::create_dir_all(srv.join("site")).unwrap();
    fs::create_dir_all(local.join("x")).unwrap();
    let port = start_server(srv.clone());
    let f = local.join("x").join("a.txt");
    fs::write(&f, "v").unwrap();
    let sync = r#""remote_root":"site","upload_time_skew_seconds":0,"multi_deploy_mode":"targets_only",
"deploy_targets":[{"enabled":true,"label":"only","remote_append_path":"t"}]"#;
    let cfg = write_cfg(t.path(), port, &local, sync);
    assert_eq!(run(&cfg, &f, &data), "uploaded");
    assert!(!srv.join("site/x/a.txt").exists());
    assert_eq!(fs::read_to_string(srv.join("site/x/t/a.txt")).unwrap(), "v");
}

#[test]
fn profile_import_list_and_upload_via_profile() {
    let t = tempfile::tempdir().unwrap();
    let srv = t.path().join("srv");
    let local = t.path().join("local");
    let data = t.path().join("data");
    fs::create_dir_all(srv.join("site")).unwrap();
    fs::create_dir_all(local.join("x")).unwrap();
    let port = start_server(srv.clone());
    let f = local.join("x").join("a.txt");
    fs::write(&f, "p").unwrap();
    let cfg = write_cfg(t.path(), port, &local, r#""remote_root":"site","upload_time_skew_seconds":0"#);
    let exe = env!("CARGO_BIN_EXE_ftp-auto-sync");
    let out = Command::new(exe)
        .args(["--import-profile", cfg.to_str().unwrap(), "--profile-name", "My Shop"])
        .env("FTP_AUTOSYNC_DATA_DIR", &data)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("imported id=1"));
    let out = Command::new(exe).args(["--list-profiles", "--search", "shop"]).env("FTP_AUTOSYNC_DATA_DIR", &data).output().unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).contains("1\tMy Shop"));
    let exp = t.path().join("exp.json");
    let ok = |args: &[&str]| {
        let o = Command::new(exe).args(args).env("FTP_AUTOSYNC_DATA_DIR", &data).output().unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    };
    ok(&["--export-profile", "1", "--export-to", exp.to_str().unwrap()]);
    assert_eq!(fs::read_to_string(&exp).unwrap(), fs::read_to_string(&cfg).unwrap());
    assert_eq!(ok(&["--duplicate-profile", "1", "--profile-name", "Copy"]), "duplicated id=2");
    assert_eq!(ok(&["--delete-profile", "2"]), "deleted");
    assert!(!ok(&["--list-profiles"]).contains("Copy"));
    let out = Command::new(exe)
        .args(["--profile", "1", "--assume-yes", "--once", f.to_str().unwrap()])
        .env("FTP_AUTOSYNC_DATA_DIR", &data)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "uploaded");
    assert_eq!(fs::read_to_string(srv.join("site/x/a.txt")).unwrap(), "p");
}
