// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1697 (v0.88.0)** — đường nhanh phương thức **không đối số** của `map`/`list`/`bytes`
//! trong interpreter, tách khỏi `goi_ham.rs` để giữ trần 1.000 dòng/tệp nguồn.

use super::*;

impl<'a> Interp<'a> {
    /// **ST-1697 (v0.88.0), ST-1703 (v0.90.0)**: `map.keys`/`map.values`, `list.reverse`, `bytes.hex`/
    /// `bytes.list`/`bytes.reverse` không đối số — bỏ hai `format!` R5c + `Vec` args rỗng +
    /// dispatch; receiver khác/tên khác ⇒ `None` rơi đường cũ (giữ nguyên lỗi/trap).
    #[inline(never)]
    pub(super) fn coll_nhanh(&self, recv: &Value, name: &str) -> Option<Value> {
        match (recv, name) {
            (Value::Map(kv), "keys") => {
                Some(Value::list(kv.iter().map(|(k, _)| k.clone()).collect()))
            }
            (Value::Map(kv), "values") => {
                Some(Value::list(kv.iter().map(|(_, v)| v.clone()).collect()))
            }
            (Value::List(xs), "reverse") => {
                let mut out: Vec<Value> = xs.to_vec();
                out.reverse();
                Some(Value::list(out))
            }
            (Value::Bytes(bs), "hex") => {
                const HEX: &[u8; 16] = b"0123456789abcdef";
                let mut out = String::with_capacity(bs.len() * 2);
                for &b in bs {
                    out.push(HEX[(b >> 4) as usize] as char);
                    out.push(HEX[(b & 0x0f) as usize] as char);
                }
                Some(Value::Str(out))
            }
            (Value::Bytes(bs), "list") => Some(Value::list(
                bs.iter().map(|&b| Value::Int(b as i64)).collect(),
            )),
            (Value::Bytes(bs), "reverse") => {
                let mut out = bs.clone();
                out.reverse();
                Some(Value::Bytes(out))
            }
            (Value::Bytes(bs), "to_ascii_lowercase") => {
                let mut out = bs.clone();
                out.make_ascii_lowercase();
                Some(Value::Bytes(out))
            }
            (Value::Bytes(bs), "to_ascii_uppercase") => {
                let mut out = bs.clone();
                out.make_ascii_uppercase();
                Some(Value::Bytes(out))
            }
            _ => None,
        }
    }
}
