//! プロファイル保存(`profile_store.py` の移植)。Python 版と同じ SQLite の表を使うので、
//! 既存の `profiles.db` をそのまま読み書きできる。最大 100,000 件。
use crate::paths::app_data_dir;
use chrono::Local;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::{Path, PathBuf};

pub const MAX_PROFILES: i64 = 100_000;

pub fn profiles_db_path() -> PathBuf {
    app_data_dir().join("profiles.db")
}

pub struct ProfileStore {
    conn: Connection,
}

fn now() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

fn name_or(s: &str, default: &str) -> String {
    let t = s.trim();
    if t.is_empty() { default.to_string() } else { t.to_string() }
}

impl ProfileStore {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        conn.busy_timeout(std::time::Duration::from_secs(30)).map_err(|e| e.to_string())?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS profiles (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                display_name TEXT NOT NULL,
                config_json TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_profiles_name ON profiles(display_name);
            CREATE TABLE IF NOT EXISTS meta (k TEXT PRIMARY KEY, v TEXT NOT NULL);",
        )
        .map_err(|e| e.to_string())?;
        Ok(ProfileStore { conn })
    }

    pub fn count(&self) -> Result<i64, String> {
        self.conn.query_row("SELECT COUNT(*) FROM profiles", [], |r| r.get(0)).map_err(|e| e.to_string())
    }

    /// 名前の部分一致(大文字小文字を区別しない)。空なら更新が新しい順。
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<(i64, String)>, String> {
        let q = query.trim();
        let (sql, arg) = if q.is_empty() {
            ("SELECT id, display_name FROM profiles ORDER BY updated_at DESC LIMIT ?1", String::new())
        } else {
            (
                "SELECT id, display_name FROM profiles WHERE LOWER(display_name) LIKE LOWER(?2) ORDER BY display_name LIMIT ?1",
                format!("%{q}%"),
            )
        };
        let mut st = self.conn.prepare(sql).map_err(|e| e.to_string())?;
        let map = |r: &rusqlite::Row| -> rusqlite::Result<(i64, String)> { Ok((r.get(0)?, r.get(1)?)) };
        let rows = if q.is_empty() { st.query_map(params![limit as i64], map) } else { st.query_map(params![limit as i64, arg], map) }
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    /// (表示名, 設定 JSON 文字列)
    pub fn get(&self, id: i64) -> Result<Option<(String, String)>, String> {
        self.conn
            .query_row("SELECT display_name, config_json FROM profiles WHERE id = ?1", params![id], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()
            .map_err(|e| e.to_string())
    }

    pub fn create(&self, display_name: &str, config_json: &str) -> Result<i64, String> {
        if self.count()? >= MAX_PROFILES {
            return Err(format!("プロファイルは最大 {MAX_PROFILES} 件までです。"));
        }
        let t = now();
        self.conn
            .execute(
                "INSERT INTO profiles (display_name, config_json, created_at, updated_at) VALUES (?1,?2,?3,?3)",
                params![name_or(display_name, "無題"), config_json, t],
            )
            .map_err(|e| e.to_string())?;
        Ok(self.conn.last_insert_rowid())
    }

    #[allow(dead_code)] // 画面版で使う予定(単体試験あり)
    pub fn update(&self, id: i64, display_name: &str, config_json: &str) -> Result<(), String> {
        let n = self
            .conn
            .execute(
                "UPDATE profiles SET display_name = ?1, config_json = ?2, updated_at = ?3 WHERE id = ?4",
                params![name_or(display_name, "無題"), config_json, now(), id],
            )
            .map_err(|e| e.to_string())?;
        if n == 0 {
            return Err(format!("プロファイル id={id} が見つかりません"));
        }
        Ok(())
    }

    pub fn delete(&self, id: i64) -> Result<(), String> {
        self.conn.execute("DELETE FROM profiles WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn duplicate(&self, id: i64, new_name: &str) -> Result<i64, String> {
        let (_n, cfg) = self.get(id)?.ok_or_else(|| format!("プロファイル id={id} が見つかりません"))?;
        self.create(&name_or(new_name, "COPY"), &cfg)
    }

    #[allow(dead_code)] // 画面版で使う予定(単体試験あり)
    pub fn last_profile_id(&self) -> Result<Option<i64>, String> {
        let v: Option<String> = self
            .conn
            .query_row("SELECT v FROM meta WHERE k = 'last_profile_id'", [], |r| r.get(0))
            .optional()
            .map_err(|e| e.to_string())?;
        Ok(v.and_then(|s| s.parse().ok()))
    }

    pub fn set_last_profile_id(&self, id: Option<i64>) -> Result<(), String> {
        match id {
            Some(i) => self.conn.execute("INSERT OR REPLACE INTO meta (k, v) VALUES ('last_profile_id', ?1)", params![i.to_string()]),
            None => self.conn.execute("DELETE FROM meta WHERE k = 'last_profile_id'", []),
        }
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// JSON ファイルを取り込む(ルートはオブジェクトのみ)。
    pub fn import_json_file(&self, src: &Path, display_name: &str) -> Result<i64, String> {
        let text = std::fs::read_to_string(src).map_err(|e| format!("{}: {e}", src.display()))?;
        let v = rjson::parse_secure(&text, &rjson::Limits::default()).map_err(|e| format!("JSON が不正です: {e}"))?;
        if !v.is_object() {
            return Err("JSON のルートはオブジェクトである必要があります。".into());
        }
        self.create(&name_or(display_name, "import"), &text)
    }

    pub fn export_config_json(&self, id: i64, dest: &Path) -> Result<(), String> {
        let (_n, cfg) = self.get(id)?.ok_or_else(|| format!("プロファイル id={id} が見つかりません"))?;
        std::fs::write(dest, cfg).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (tempfile::TempDir, ProfileStore) {
        let d = tempfile::tempdir().unwrap();
        let s = ProfileStore::open(&d.path().join("p.db")).unwrap();
        (d, s)
    }

    #[test]
    fn crud_search_duplicate_and_last() {
        let (_d, s) = store();
        let a = s.create("Shop A", r#"{"ftp":{"host":"a"}}"#).unwrap();
        let b = s.create("blog b", "{}").unwrap();
        assert_eq!(s.count().unwrap(), 2);
        assert_eq!(s.search("SHOP", 10).unwrap(), vec![(a, "Shop A".into())]);
        assert_eq!(s.search("", 10).unwrap().len(), 2);
        s.update(b, "  ", "{\"x\":1}").unwrap();
        assert_eq!(s.get(b).unwrap().unwrap(), ("無題".into(), "{\"x\":1}".into()));
        let c = s.duplicate(a, "").unwrap();
        assert_eq!(s.get(c).unwrap().unwrap().0, "COPY");
        s.set_last_profile_id(Some(a)).unwrap();
        assert_eq!(s.last_profile_id().unwrap(), Some(a));
        s.set_last_profile_id(None).unwrap();
        assert_eq!(s.last_profile_id().unwrap(), None);
        s.delete(a).unwrap();
        assert!(s.get(a).unwrap().is_none());
        assert!(s.update(999, "x", "{}").is_err());
    }

    #[test]
    fn import_export_roundtrip_and_rejects_non_object() {
        let (d, s) = store();
        let f = d.path().join("c.json");
        std::fs::write(&f, r#"{"sync":{"local_root":"C:\\x"}}"#).unwrap();
        let id = s.import_json_file(&f, "imp").unwrap();
        let out = d.path().join("o.json");
        s.export_config_json(id, &out).unwrap();
        assert_eq!(std::fs::read_to_string(&out).unwrap(), std::fs::read_to_string(&f).unwrap());
        std::fs::write(&f, "[1]").unwrap();
        assert!(s.import_json_file(&f, "bad").is_err());
    }

    #[test]
    fn reopening_keeps_data() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("p.db");
        let id = ProfileStore::open(&p).unwrap().create("keep", "{}").unwrap();
        assert!(ProfileStore::open(&p).unwrap().get(id).unwrap().is_some());
    }
}
