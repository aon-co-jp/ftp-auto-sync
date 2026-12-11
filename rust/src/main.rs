//! ftp-auto-sync(Rust 版・中核)。ローカルフォルダを監視して FTP/FTPS へ自動アップロードする。
mod anchor;
mod config;
mod download;
mod multi;
mod ftpx;
mod paths;
mod prepare;
mod pyjson;
mod scope;
mod watcher;

use clap::Parser;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{atomic::AtomicBool, Arc};

#[derive(Parser)]
#[command(version, about = "ローカルの変更を FTP へ自動アップロード(CLI)")]
struct Args {
    /// 設定 JSON のパス
    #[arg(short, long, default_value = "config.json")]
    config: PathBuf,
    /// マッピングの確認を聞かずに承認する(非対話実行用)
    #[arg(long)]
    assume_yes: bool,
    /// 接続テスト(NOOP)だけ行って終了する
    #[arg(long)]
    test_login: bool,
    /// 監視せず、指定したファイルを 1 回だけアップロードして終了する
    #[arg(long, value_name = "FILE")]
    once: Option<PathBuf>,
    /// サーバー → ローカルへ再帰ダウンロード(Ver3 逆同期)。保存先は sync.v3_reverse_local
    #[arg(long)]
    download: bool,
}

fn ask_stdin(msg: &str) -> bool {
    println!("\n{}\n{msg}\n{}", "=".repeat(60), "=".repeat(60));
    print!("続行しますか? [y/N]: ");
    let _ = std::io::stdout().flush();
    let mut s = String::new();
    let _ = std::io::stdin().read_line(&mut s);
    matches!(s.trim().to_lowercase().as_str(), "y" | "yes")
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let args = Args::parse();
    if let Err(e) = real_main(args) {
        log::error!("{e}");
        std::process::exit(1);
    }
}

fn real_main(args: Args) -> Result<(), String> {
    if !args.config.is_file() {
        return Err(format!("設定ファイルがありません: {}", args.config.display()));
    }
    let cfg = config::load(&args.config)?;
    if args.test_login {
        ftpx::test_login(&cfg.ftp)?;
        println!("OK");
        return Ok(());
    }
    if args.download {
        let (f, d) = download::run(&cfg)?;
        println!("downloaded files={f} dirs={d}");
        return Ok(());
    }
    let ask: Box<dyn Fn(&str) -> bool> = if args.assume_yes { Box::new(|_| true) } else { Box::new(ask_stdin) };
    let Some(mapping) = prepare::prepare(&cfg, ask.as_ref())? else {
        log::info!("ユーザーがキャンセルしたため終了します。");
        return Ok(());
    };
    if let Some(file) = args.once {
        let root = std::fs::canonicalize(&cfg.sync.local_root).map_err(|e| e.to_string())?;
        let up = watcher::upload_one(&cfg, &root, &mapping, &file)?;
        println!("{}", if up { "uploaded" } else { "skipped" });
        return Ok(());
    }
    let stop = Arc::new(AtomicBool::new(false));
    watcher::run(&cfg, &mapping, stop)
}
