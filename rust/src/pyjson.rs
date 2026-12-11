//! Python の `json.dumps(sort_keys=True, ensure_ascii=True)` と同じ文字列を作る最小エンコーダー。
//! 承認ファイルの署名(SHA-256)を Python 版と互換にするため(既存の承認を引き継げる)。
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub enum J {
    S(String),
    I(i64),
    L(Vec<J>),
    O(BTreeMap<String, J>),
}

fn esc(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 || (c as u32) > 0x7e => {
                let mut buf = [0u16; 2];
                for u in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{:04x}", u));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

pub fn dumps(v: &J) -> String {
    let mut out = String::new();
    write(v, &mut out);
    out
}

fn write(v: &J, out: &mut String) {
    match v {
        J::S(s) => esc(s, out),
        J::I(i) => out.push_str(&i.to_string()),
        J::L(l) => {
            out.push('[');
            for (i, x) in l.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write(x, out);
            }
            out.push(']');
        }
        J::O(m) => {
            out.push('{');
            for (i, (k, x)) in m.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                esc(k, out);
                out.push_str(": ");
                write(x, out);
            }
            out.push('}');
        }
    }
}

pub fn sha256_hex(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}
