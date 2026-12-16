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

/// Thành phần URL sau khi tách (RFC 3986). Trường `Option` giữ **có mặt/không** để
/// `join` phân biệt `?` rỗng với không có query.
#[derive(Clone, Debug, Default, PartialEq)]
struct ThanhPhan {
    scheme: Option<String>,
    co_authority: bool,
    userinfo: Option<String>,
    host: Option<String>,
    port: Option<String>,
    path: String,
    query: Option<String>,
    fragment: Option<String>,
}

fn port_hop_le(p: &str) -> Result<Option<String>, String> {
    if p.is_empty() {
        return Ok(None);
    }
    if !p.bytes().all(|b| b.is_ascii_digit()) {
        return Err("port không hợp lệ (phải là chữ số)".to_string());
    }
    let v: u64 = p
        .parse()
        .map_err(|_| "port không hợp lệ (phải là 0..=65535)".to_string())?;
    if v > 65535 {
        return Err("port không hợp lệ (phải là 0..=65535)".to_string());
    }
    Ok(Some(p.to_string()))
}

fn tach_host_port(hostport: &str) -> Result<(String, Option<String>), String> {
    if let Some(rest) = hostport.strip_prefix('[') {
        let dong = rest.find(']').ok_or_else(|| "IPv6 thiếu `]`".to_string())?;
        let host = format!("[{}]", &rest[..dong]);
        let sau = &rest[dong + 1..];
        return match sau.strip_prefix(':') {
            Some(p) => Ok((host, port_hop_le(p)?)),
            None if sau.is_empty() => Ok((host, None)),
            None => Err(format!("sau `]` phải là `:port`, gặp `{sau}`")),
        };
    }
    match hostport.rsplit_once(':') {
        Some((h, _)) if h.contains(':') => {
            Err("host chứa `:` phải bọc trong `[` `]` (IPv6)".to_string())
        }
        Some((h, p)) => Ok((h.to_string(), port_hop_le(p)?)),
        None => Ok((hostport.to_string(), None)),
    }
}

fn tach(s: &str) -> Result<ThanhPhan, String> {
    let (rest, fragment) = match s.split_once('#') {
        Some((a, b)) => (a, Some(b.to_string())),
        None => (s, None),
    };
    let (rest, query) = match rest.split_once('?') {
        Some((a, b)) => (a, Some(b.to_string())),
        None => (rest, None),
    };
    let (scheme, rest) = match rest.find(':') {
        Some(i) => {
            let cand = &rest[..i];
            let hop_le = !cand.is_empty()
                && cand.as_bytes()[0].is_ascii_alphabetic()
                && cand
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'));
            if hop_le {
                (Some(cand.to_string()), &rest[i + 1..])
            } else {
                (None, rest)
            }
        }
        None => (None, rest),
    };
    let (co_authority, userinfo, host, port, path) = match rest.strip_prefix("//") {
        Some(after) => {
            let end = after.find('/').unwrap_or(after.len());
            let authority = &after[..end];
            let path = after[end..].to_string();
            let (userinfo, hostport) = match authority.rsplit_once('@') {
                Some((u, h)) => (Some(u.to_string()), h),
                None => (None, authority),
            };
            let (host, port) = tach_host_port(hostport)?;
            (true, userinfo, Some(host), port, path)
        }
        None => (false, None, None, None, rest.to_string()),
    };
    Ok(ThanhPhan {
        scheme,
        co_authority,
        userinfo,
        host,
        port,
        path,
        query,
        fragment,
    })
}

fn pop_segment(out: &mut String) {
    match out.rfind('/') {
        Some(i) => out.truncate(i),
        None => out.clear(),
    }
}

/// RFC 3986 §5.2.4 — bỏ `.`/`..` khỏi đường dẫn tuyệt đối/tương đối.
fn remove_dot(path: &str) -> String {
    let mut input = path;
    let mut out = String::new();
    while !input.is_empty() {
        if let Some(r) = input.strip_prefix("../") {
            input = r;
        } else if let Some(r) = input.strip_prefix("./") {
            input = r;
        } else if input.starts_with("/./") {
            input = &input[2..];
        } else if input == "/." {
            input = "/";
        } else if input.starts_with("/../") {
            input = &input[3..];
            pop_segment(&mut out);
        } else if input == "/.." {
            input = "/";
            pop_segment(&mut out);
        } else if input == "." || input == ".." {
            input = "";
        } else {
            let start = usize::from(input.starts_with('/'));
            let end = input[start..]
                .find('/')
                .map(|i| start + i)
                .unwrap_or(input.len());
            out.push_str(&input[..end]);
            input = &input[end..];
        }
    }
    out
}

fn merge(base: &ThanhPhan, rel_path: &str) -> String {
    if base.co_authority && base.path.is_empty() {
        format!("/{rel_path}")
    } else {
        match base.path.rfind('/') {
            Some(i) => format!("{}{rel_path}", &base.path[..=i]),
            None => rel_path.to_string(),
        }
    }
}

fn giai(base: &ThanhPhan, rel: &ThanhPhan) -> ThanhPhan {
    let mut t = ThanhPhan::default();
    if rel.scheme.is_some() {
        t = rel.clone();
        t.path = remove_dot(&rel.path);
        return t;
    }
    t.scheme = base.scheme.clone();
    if rel.co_authority {
        t.co_authority = true;
        t.userinfo = rel.userinfo.clone();
        t.host = rel.host.clone();
        t.port = rel.port.clone();
        t.path = remove_dot(&rel.path);
        t.query = rel.query.clone();
    } else {
        t.co_authority = base.co_authority;
        t.userinfo = base.userinfo.clone();
        t.host = base.host.clone();
        t.port = base.port.clone();
        if rel.path.is_empty() {
            t.path = base.path.clone();
            t.query = rel.query.clone().or_else(|| base.query.clone());
        } else if rel.path.starts_with('/') {
            t.path = remove_dot(&rel.path);
            t.query = rel.query.clone();
        } else {
            t.path = remove_dot(&merge(base, &rel.path));
            t.query = rel.query.clone();
        }
    }
    t.fragment = rel.fragment.clone();
    t
}

fn dung(t: &ThanhPhan) -> String {
    let mut s = String::new();
    if let Some(sc) = &t.scheme {
        s.push_str(sc);
        s.push(':');
    }
    if t.co_authority {
        s.push_str("//");
        if let Some(u) = &t.userinfo {
            s.push_str(u);
            s.push('@');
        }
        if let Some(h) = &t.host {
            s.push_str(h);
        }
        if let Some(p) = &t.port {
            s.push(':');
            s.push_str(p);
        }
    }
    s.push_str(&t.path);
    if let Some(q) = &t.query {
        s.push('?');
        s.push_str(q);
    }
    if let Some(f) = &t.fragment {
        s.push('#');
        s.push_str(f);
    }
    s
}

fn thanh_phan_value(t: &ThanhPhan) -> Value {
    let cap = |o: &Option<String>| o.clone().unwrap_or_default();
    Value::ok(Value::map(vec![
        (Value::Str("scheme".into()), Value::Str(cap(&t.scheme))),
        (Value::Str("userinfo".into()), Value::Str(cap(&t.userinfo))),
        (Value::Str("host".into()), Value::Str(cap(&t.host))),
        (Value::Str("port".into()), Value::Str(cap(&t.port))),
        (Value::Str("path".into()), Value::Str(t.path.clone())),
        (Value::Str("query".into()), Value::Str(cap(&t.query))),
        (Value::Str("fragment".into()), Value::Str(cap(&t.fragment))),
    ]))
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::UrlParse => {
            let s = chuoi(name, &args[0], 0, span)?;
            match tach(s) {
                Ok(t) => Ok(thanh_phan_value(&t)),
                Err(e) => Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: {e}"),
                    None,
                ))),
            }
        }
        StdId::UrlJoin => {
            let base_s = chuoi(name, &args[0], 0, span)?;
            let rel_s = chuoi(name, &args[1], 1, span)?;
            let base = match tach(base_s) {
                Ok(t) => t,
                Err(e) => {
                    return Ok(Value::err(Value::ban_ghi_error(
                        format!("`{name}`: base không hợp lệ: {e}"),
                        None,
                    )))
                }
            };
            if base.scheme.is_none() {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: base phải là URL tuyệt đối (có scheme)"),
                    None,
                )));
            }
            let rel = match tach(rel_s) {
                Ok(t) => t,
                Err(e) => {
                    return Ok(Value::err(Value::ban_ghi_error(
                        format!("`{name}`: rel không hợp lệ: {e}"),
                        None,
                    )))
                }
            };
            Ok(Value::ok(Value::Str(dung(&giai(&base, &rel)))))
        }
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
            // **Sóng 185 (VD-582)**: giữ **thứ tự xuất hiện đầu** như mọi map khác của ngôn
            // ngữ (trùng khoá cập nhật giá trị tại chỗ, last-wins) thay vì sắp khoá như trước.
            let mut m = vis_core::value::VisMap::new();
            for cap in s.split('&').filter(|p| !p.is_empty()) {
                let (k, v) = match cap.split_once('=') {
                    Some((k, v)) => (k, v),
                    None => (cap, ""),
                };
                // Query lenient: cặp hỏng percent/UTF-8 giữ nguyên văn thay vì trap cả chuỗi.
                let k = giai_ma(k, true).unwrap_or_else(|_| k.to_string());
                let v = giai_ma(v, true).unwrap_or_else(|_| v.to_string());
                m.insert(Value::Str(k), Value::Str(v));
            }
            Ok(Value::map_tu(m))
        }
        StdId::UrlBuildQuery => {
            let Value::Map(m) = &args[0] else {
                return Err(loi_dich(
                    format!("`{name}`: đối số 1 cần `map[str, str]`"),
                    span,
                    vis_diag::MsgId::ArgTypeMismatch,
                    [
                        name.to_string(),
                        "1".to_string(),
                        "map[str,str]".to_string(),
                        args[0].show(),
                    ],
                ));
            };
            let mut cap: Vec<(String, String)> = Vec::with_capacity(m.len());
            for (k, v) in m.iter() {
                let (Value::Str(k), Value::Str(v)) = (k, v) else {
                    return Err(loi_dich(
                        format!("`{name}`: map phải có khoá/giá trị `str`"),
                        span,
                        vis_diag::MsgId::ArgTypeMismatch,
                        [
                            name.to_string(),
                            "1".to_string(),
                            "map[str,str]".to_string(),
                            format!("{}:{}", k.show(), v.show()),
                        ],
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

    #[test]
    fn st975_url_port_hop_le_bien() {
        assert_eq!(port_hop_le("").unwrap(), None);
        assert_eq!(port_hop_le("0").unwrap(), Some("0".to_string()));
        assert_eq!(port_hop_le("80").unwrap(), Some("80".to_string()));
        assert_eq!(port_hop_le("080").unwrap(), Some("080".to_string()));
        assert_eq!(port_hop_le("65535").unwrap(), Some("65535".to_string()));
        assert!(port_hop_le("65536").is_err());
        assert!(port_hop_le("99999").is_err());
        assert!(port_hop_le("12345678901234567890").is_err());
        assert!(port_hop_le("80x").is_err());
        assert!(port_hop_le("+80").is_err());
        assert!(port_hop_le(" 80").is_err());
        assert!(port_hop_le("80 ").is_err());
        assert_eq!(
            tach_host_port("[::1]:99999").unwrap_err(),
            "port không hợp lệ (phải là 0..=65535)"
        );
        assert_eq!(
            tach_host_port("[::1]:65535").unwrap(),
            ("[::1]".to_string(), Some("65535".to_string()))
        );
        assert_eq!(
            tach_host_port("[::1]:0").unwrap(),
            ("[::1]".to_string(), Some("0".to_string()))
        );
        assert_eq!(
            tach_host_port("[::1]:").unwrap(),
            ("[::1]".to_string(), None)
        );
        assert_eq!(
            tach_host_port("x:080").unwrap(),
            ("x".to_string(), Some("080".to_string()))
        );
        assert_eq!(
            tach_host_port("x:0").unwrap(),
            ("x".to_string(), Some("0".to_string()))
        );
        assert_eq!(tach_host_port("x:").unwrap(), ("x".to_string(), None));
        assert_eq!(
            tach_host_port("x:65536").unwrap_err(),
            "port không hợp lệ (phải là 0..=65535)"
        );
        assert!(tach_host_port("x:+80").is_err());
        assert!(tach_host_port("a:80:90").is_err());
        assert!(tach_host_port("a:b:80").is_err());
    }
}

#[cfg(test)]
mod tests_rfc3986 {
    use super::*;

    fn ok_str(v: Value) -> String {
        match v {
            Value::Enum(e) if e.variant == "Ok" => match &e.args[0] {
                Value::Str(s) => s.clone(),
                other => panic!("Ok phải str, được {other:?}"),
            },
            other => panic!("cần Ok, được {other:?}"),
        }
    }

    #[test]
    fn parse_thanh_phan() {
        let t = tach("http://user:pass@[::1]:8080/p/a?q=1#f").unwrap();
        assert_eq!(t.scheme.as_deref(), Some("http"));
        assert_eq!(t.userinfo.as_deref(), Some("user:pass"));
        assert_eq!(t.host.as_deref(), Some("[::1]"));
        assert_eq!(t.port.as_deref(), Some("8080"));
        assert_eq!(t.path, "/p/a");
        assert_eq!(t.query.as_deref(), Some("q=1"));
        assert_eq!(t.fragment.as_deref(), Some("f"));
        // Không authority (mailto) và file:///path.
        let m = tach("mailto:a@b").unwrap();
        assert_eq!(m.scheme.as_deref(), Some("mailto"));
        assert!(!m.co_authority);
        assert_eq!(m.path, "a@b");
        let f = tach("file:///tmp/x").unwrap();
        assert!(f.co_authority);
        assert_eq!(f.host.as_deref(), Some(""));
        assert_eq!(f.path, "/tmp/x");
        assert!(tach("http://h:abc/").is_err());
    }

    #[test]
    fn join_rfc3986_5_4() {
        let base = "http://a/b/c/d;p?q";
        for (rel, want) in [
            ("g:h", "g:h"),
            ("g", "http://a/b/c/g"),
            ("./g", "http://a/b/c/g"),
            ("g/", "http://a/b/c/g/"),
            ("/g", "http://a/g"),
            ("//g", "http://g"),
            ("?y", "http://a/b/c/d;p?y"),
            ("g?y", "http://a/b/c/g?y"),
            ("#s", "http://a/b/c/d;p?q#s"),
            ("g#s", "http://a/b/c/g#s"),
            ("g?y#s", "http://a/b/c/g?y#s"),
            (";x", "http://a/b/c/;x"),
            ("g;x", "http://a/b/c/g;x"),
            ("g;x?y#s", "http://a/b/c/g;x?y#s"),
            ("", "http://a/b/c/d;p?q"),
            (".", "http://a/b/c/"),
            ("./", "http://a/b/c/"),
            ("..", "http://a/b/"),
            ("../", "http://a/b/"),
            ("../g", "http://a/b/g"),
            ("../..", "http://a/"),
            ("../../", "http://a/"),
            ("../../g", "http://a/g"),
        ] {
            let v = goi(
                StdId::UrlJoin,
                &[Value::Str(base.into()), Value::Str(rel.into())],
                Span::default(),
            )
            .unwrap();
            assert_eq!(ok_str(v), want, "rel={rel:?}");
        }
    }

    #[test]
    fn parse_tra_map_va_join_loi_base() {
        let v = goi(
            StdId::UrlParse,
            &[Value::Str("https://x/y?q#f".into())],
            Span::default(),
        )
        .unwrap();
        let Value::Enum(e) = v else {
            panic!("cần Ok")
        };
        assert_eq!(e.variant, "Ok");
        let Value::Map(m) = &e.args[0] else {
            panic!("cần map")
        };
        assert_eq!(m.len(), 7);
        let v = goi(
            StdId::UrlJoin,
            &[Value::Str("/rel".into()), Value::Str("x".into())],
            Span::default(),
        )
        .unwrap();
        assert!(matches!(v, Value::Enum(e) if e.variant == "Err"));
    }
}
