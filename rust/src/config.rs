//! 設定(Python 版 `config.json` と同じ形)。JSON は RS-JSON の `from_str_secure` で読む(サイズ・深さ・重複キーの上限つき)。
use serde::{Deserialize, Serialize};
use std::path::Path;

fn t() -> bool { true }
fn port() -> u16 { 21 }
fn timeout() -> u64 { 60 }
fn debounce() -> f64 { 1.0 }
fn neg1() -> i64 { -1 }
fn depth6() -> i64 { 6 }
fn skew() -> f64 { 2.0 }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FtpCfg {
    pub host: String,
    #[serde(default = "port")]
    pub port: u16,
    pub username: String,
    pub password: Option<String>,
    pub password_env: Option<String>,
    pub auth_key: Option<String>,
    pub auth_key_env: Option<String>,
    pub use_tls: bool,
    #[serde(default = "t")]
    pub passive: bool,
    #[serde(default = "timeout")]
    pub timeout: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DeltaMapping {
    pub local_segment: String,
    pub remote_folder_names: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RewritePair {
    pub find: String,
    pub replace: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DeployTarget {
    pub enabled: bool,
    pub label: String,
    #[serde(default = "t")]
    pub use_main_ftp: bool,
    pub host: String,
    #[serde(default = "port")]
    pub port: u16,
    pub username: String,
    pub password: String,
    pub use_tls: bool,
    #[serde(default = "t")]
    pub passive: bool,
    pub remote_append_path: String,
    pub local_path_contains: String,
    pub local_path_prefix: String,
    pub filename_glob: String,
    pub rewrite_pairs: Vec<RewritePair>,
    pub rewrite_extensions: String,
}

impl Default for DeployTarget {
    fn default() -> Self {
        DeployTarget {
            enabled: false,
            label: String::new(),
            use_main_ftp: true,
            host: String::new(),
            port: 21,
            username: String::new(),
            password: String::new(),
            use_tls: false,
            passive: true,
            remote_append_path: String::new(),
            local_path_contains: String::new(),
            local_path_prefix: String::new(),
            filename_glob: String::new(),
            rewrite_pairs: vec![],
            rewrite_extensions: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SyncCfg {
    pub local_root: String,
    pub remote_root: String,
    pub deploy_targets: Vec<DeployTarget>,
    pub v3_reverse_local: String,
    pub v3_reverse_remote_override: String,
    #[serde(default = "debounce")]
    pub debounce_seconds: f64,
    #[serde(default = "neg1")]
    pub max_sync_directory_depth: i64,
    #[serde(default = "t")]
    pub backup_remote_previous: bool,
    #[serde(default = "t")]
    pub recursive: bool,
    pub use_anchor_sync: bool,
    #[serde(default = "t")]
    pub anchor_auto_match: bool,
    pub anchor_folder_name: String,
    #[serde(default = "depth6")]
    pub max_anchor_search_depth: i64,
    #[serde(default = "t")]
    pub only_upload_if_local_newer: bool,
    pub sync_default_domain_scope: bool,
    #[serde(default = "t")]
    pub sync_skip_under_app_datadir: bool,
    pub sync_star_exclude_rel_roots: Vec<String>,
    pub sync_mark_include_rel_roots: Vec<String>,
    pub delta_folder_mappings: Vec<DeltaMapping>,
    #[serde(default = "skew")]
    pub upload_time_skew_seconds: f64,
    pub ai_anchor_sync: bool,
    pub exclude_names: Vec<String>,
    pub exclude_extensions: Vec<String>,
    /// Python 版にあるが Rust 版の中核では未対応の機能(指定されても無視して警告する)
    pub multi_deploy_mode: String,
    pub ai_rewrite_on_upload: bool,
    pub v2_git_ai_prompt: bool,
}

impl Default for SyncCfg {
    fn default() -> Self {
        Self {
            local_root: String::new(),
            remote_root: String::new(),
            deploy_targets: vec![],
            v3_reverse_local: String::new(),
            v3_reverse_remote_override: String::new(),
            debounce_seconds: 1.0,
            max_sync_directory_depth: -1,
            backup_remote_previous: true,
            recursive: true,
            use_anchor_sync: false,
            anchor_auto_match: true,
            anchor_folder_name: String::new(),
            max_anchor_search_depth: 6,
            only_upload_if_local_newer: true,
            sync_default_domain_scope: false,
            sync_skip_under_app_datadir: true,
            sync_star_exclude_rel_roots: vec![],
            sync_mark_include_rel_roots: vec![],
            delta_folder_mappings: vec![],
            upload_time_skew_seconds: 2.0,
            ai_anchor_sync: false,
            exclude_names: vec![],
            exclude_extensions: vec![],
            multi_deploy_mode: "off".into(),
            ai_rewrite_on_upload: false,
            v2_git_ai_prompt: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub ftp: FtpCfg,
    pub sync: SyncCfg,
}

pub fn load(path: &Path) -> Result<Config, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("設定を読めません {}: {e}", path.display()))?;
    parse(&text)
}

pub fn parse(text: &str) -> Result<Config, String> {
    let limits = rjson::Limits::default();
    rjson::from_str_secure::<Config>(text, &limits).map_err(|e| format!("設定の形式が正しくありません: {e}"))
}
