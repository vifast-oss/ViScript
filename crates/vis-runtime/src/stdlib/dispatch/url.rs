// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 122 (VD-519)** — `std.url`: percent-encode/decode + query string.
//!
//! `url.encode` giữ nguyên tập unreserved RFC 3986 (`A-Z a-z 0-9 - . _ ~`), mọi byte
//! khác của UTF-8 thành `%XX` **chữ hoa**. `url.decode` là nghịch đảo **không** đổi `+`
//! thành space (đó là quy ước form/query, không phải path). `parse_query`/`build_query`
//! dùng quy ước query: `+` = space, cặp `k=v`, khoá sắp xếp khi dựng để tất định.

use super::super::*;

const HEX: &[u8; 16] = b"0123456789ABCDEF";

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn ma_hoa(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0F) as usize] as char);
        }
    }
    out
}

/// Giải mã percent; `cong` ⇒ `+` thành space (query). Trả `Err` nếu `%` hỏng hoặc
/// chuỗi byte sau giải mã không phải UTF-8 hợp lệ.
fn giai_ma(s: &str, cong: bool) -> Result<String, String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' => {
                let h = b
                    .get(i + 1)
                    .and_then(|&x| hex_val(x))
                    .ok_or_else(|| format!("`%` không hợp lệ tại byte {i}"))?;
                let l = b
                    .get(i + 2)
                    .and_then(|&x| hex_val(x))
                    .ok_or_else(|| format!("`%` không hợp lệ tại byte {i}"))?;
                out.push((h << 4) | l);
                i += 3;
            }
            b'+' if cong => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| "chuỗi sau giải mã không phải UTF-8 hợp lệ".to_string())
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::UrlEncode => {
            let s = chuoi(name, &args[0], 0, span)?;
            Ok(Value::Str(ma_hoa(s)))
        }
        StdId::UrlDecode => {
            let s = chuoi(name, &args[0], 0, span)?;
            match giai_ma(s, false) {
                Ok(v) => Ok(Value::ok(Value::Str(v))),
                Err(e) => Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: {e}"),
                    None,
                ))),
            }
        }
        StdId::UrlParseQuery => {
            let s = chuoi(name, &args[0], 0, span)?;
            let mut m: std::collections::BTreeMap<String, String> =
                std::collections::BTreeMap::new();
            for cap in s.split('&').filter(|p| !p.is_empty()) {
                let (k, v) = match cap.split_once('=') {
                    Some((k, v)) => (k, v),
                    None => (cap, ""),
                };
                // Query lenient: cặp hỏng percent/UTF-8 giữ nguyên văn thay vì trap cả chuỗi.
                let k = giai_ma(k, true).unwrap_or_else(|_| k.to_string());
                let v = giai_ma(v, true).unwrap_or_else(|_| v.to_string());
                // Last-wins — cùng quy ước map/header hiện có.
                m.insert(k, v);
            }
            Ok(Value::map(
                m.into_iter()
                    .map(|(k, v)| (Value::Str(k), Value::Str(v)))
                    .collect(),
            ))
        }
        StdId::UrlBuildQuery => {
            let Value::Map(m) = &args[0] else {
                return Err(loi(format!("`{name}`: đối số 1 cần `map[str, str]`"), span));
            };
            let mut cap: Vec<(String, String)> = Vec::with_capacity(m.len());
            for (k, v) in m.iter() {
                let (Value::Str(k), Value::Str(v)) = (k, v) else {
                    return Err(loi(
                        format!("`{name}`: map phải có khoá/giá trị `str`"),
                        span,
                    ));
                };
                cap.push((k.clone(), v.clone()));
            }
            cap.sort_unstable_by(|a, b| a.0.cmp(&b.0));
            let mut out = String::new();
            for (k, v) in cap {
                if !out.is_empty() {
                    out.push('&');
                }
                out.push_str(&ma_hoa(&k));
                out.push('=');
                out.push_str(&ma_hoa(&v));
            }
            Ok(Value::Str(out))
        }
        _ => unreachable!("dispatch::url::goi chỉ nhận StdId::Url*"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_decode_bien() {
        assert_eq!(ma_hoa("a b/中?"), "a%20b%2F%E4%B8%AD%3F");
        assert_eq!(ma_hoa("AZaz09-._~"), "AZaz09-._~");
        assert_eq!(giai_ma("a%20b%2F%E4%B8%AD", false).unwrap(), "a b/中");
        assert!(giai_ma("%zz", false).is_err());
        assert!(giai_ma("%", false).is_err());
        assert!(giai_ma("%FF", false).is_err(), "byte 0xFF không phải UTF-8");
        // `decode` không đổi `+`; query thì có.
        assert_eq!(giai_ma("a+b", false).unwrap(), "a+b");
        assert_eq!(giai_ma("a+b", true).unwrap(), "a b");
    }

    #[test]
    fn query_last_wins_va_sap_xep() {
        let Value::Map(m) = goi(
            StdId::UrlParseQuery,
            &[Value::Str("b=x+y&a=1&a=2&flag".into())],
            Span::default(),
        )
        .unwrap() else {
            panic!("parse_query phải trả map");
        };
        let mut cap: Vec<(String, String)> = m
            .iter()
            .map(|(k, v)| match (k, v) {
                (Value::Str(k), Value::Str(v)) => (k.clone(), v.clone()),
                _ => panic!("map phải str"),
            })
            .collect();
        cap.sort_unstable();
        assert_eq!(
            cap,
            [
                ("a".to_string(), "2".to_string()),
                ("b".to_string(), "x y".to_string()),
                ("flag".to_string(), String::new())
            ]
        );
        let v = Value::map(vec![
            (Value::Str("b".into()), Value::Str("x y".into())),
            (Value::Str("a".into()), Value::Str("1".into())),
            (Value::Str("flag".into()), Value::Str(String::new())),
        ]);
        let out = goi(StdId::UrlBuildQuery, &[v], Span::default()).unwrap();
        assert!(matches!(out, Value::Str(s) if s == "a=1&b=x%20y&flag="));
    }
}
