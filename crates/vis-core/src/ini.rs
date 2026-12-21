// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 141 (VD-539)** — INI (cấu hình kiểu `[section]` + `key = value`) thuần, 0 host.
//!
//! Biểu diễn phẳng `map[str,str]`: khoá toàn cục giữ nguyên; khoá trong section thành
//! `section.key` (section **có thể** chứa `.`, khoá thì **không**). Parse: comment `;`/`#`,
//! section, value trần/`'…'`/`"…"`, trùng khoá ⇒ last-wins, lỗi kèm số dòng. Encode: khoá
//! toàn cục trước, section + khoá **sắp xếp** tất định; value quote khi cần và escape
//! `\\ \" \n \r \t`; NUL/khóa sai ⇒ `Err`.

/// Parse INI thành cặp `(khoá phẳng, value)` theo thứ tự xuất hiện (last-wins giữ vị trí đầu).
pub fn parse(src: &str) -> Result<Vec<(String, String)>, String> {
    // **ST-1459**: từ chối NUL (giống TOML/JSON và encode) để `parse`/`encode` đối xứng —
    // giá trị chứa NUL không thể mã hoá lại được; fuzz decoder phát hiện bất đối xứng này.
    if let Some(pos) = src.find('\0') {
        let dong = src[..pos].bytes().filter(|&b| b == b'\n').count() + 1;
        return Err(format!("dòng {dong}: chứa ký tự NUL"));
    }
    let src = src.strip_prefix('\u{feff}').unwrap_or(src);
    let mut out: Vec<(String, String)> = Vec::new();
    let mut section = String::new();
    for (i, raw) in src.lines().enumerate() {
        let so = i + 1;
        let line = raw.trim_end_matches('\r').trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            let Some(end) = line.find(']') else {
                return Err(format!("dòng {so}: section thiếu `]`"));
            };
            let ten = line[1..end].trim();
            if !hop_le_section(ten) {
                return Err(format!("dòng {so}: tên section `{ten}` không hợp lệ"));
            }
            let du = line[end + 1..].trim();
            if !du.is_empty() && !du.starts_with(';') && !du.starts_with('#') {
                return Err(format!("dòng {so}: ký tự thừa sau section"));
            }
            section = ten.to_string();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("dòng {so}: thiếu `=`"));
        };
        let key = k.trim();
        if !hop_le_khoa(key) {
            return Err(format!("dòng {so}: khoá `{key}` không hợp lệ"));
        }
        let day_du = if section.is_empty() {
            key.to_string()
        } else {
            format!("{section}.{key}")
        };
        let gia = doc_gia_tri(v.trim(), so)?;
        if let Some(slot) = out.iter_mut().find(|(x, _)| x == &day_du) {
            slot.1 = gia;
        } else {
            out.push((day_du, gia));
        }
    }
    Ok(out)
}

fn hop_le_khoa(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn hop_le_section(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('.')
        && !s.ends_with('.')
        && !s.contains("..")
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.')
}

fn doc_gia_tri(v: &str, so: usize) -> Result<String, String> {
    if let Some(rest) = v.strip_prefix('"') {
        let mut out = String::new();
        let mut it = rest.chars();
        loop {
            match it.next() {
                None => return Err(format!("dòng {so}: chuỗi `\"…\"` chưa đóng")),
                Some('"') => break,
                Some('\\') => match it.next() {
                    Some('\\') => out.push('\\'),
                    Some('"') => out.push('"'),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some(c) => {
                        out.push('\\');
                        out.push(c);
                    }
                    None => return Err(format!("dòng {so}: escape cụt")),
                },
                Some(c) => out.push(c),
            }
        }
        let du = it.as_str().trim();
        if !du.is_empty() && !du.starts_with(';') && !du.starts_with('#') {
            return Err(format!("dòng {so}: ký tự thừa sau chuỗi"));
        }
        return Ok(out);
    }
    if let Some(rest) = v.strip_prefix('\'') {
        let Some(end) = rest.find('\'') else {
            return Err(format!("dòng {so}: chuỗi `'…'` chưa đóng"));
        };
        let du = rest[end + 1..].trim();
        if !du.is_empty() && !du.starts_with(';') && !du.starts_with('#') {
            return Err(format!("dòng {so}: ký tự thừa sau chuỗi"));
        }
        return Ok(rest[..end].to_string());
    }
    let mut out = v;
    // **ST-1062**: quét ứng viên kế tiếp — chỉ `;/#` đứng sau khoảng trắng là comment,
    // nên `a#b ; ghi chú` vẫn cắt ở `;` (giữ `a#b`), không bỏ sót vì `#` đầu không hợp lệ.
    let pos = v
        .char_indices()
        .find(|&(p, c)| (c == ';' || c == '#') && p > 0 && v[..p].ends_with(char::is_whitespace))
        .map(|(p, _)| p);
    if let Some(pos) = pos {
        out = &v[..pos];
    }
    Ok(out.trim().to_string())
}

fn quote(s: &str) -> String {
    // **ST-1459**: giá trị mở đầu bằng `'` phải quote đôi (nếu để trần, parser hiểu là chuỗi
    // literal `'…'` chưa đóng) — fuzz encoder/parser phát hiện.
    let can = !s.is_empty()
        && !s.starts_with('\'')
        && s.chars()
            .all(|c| !matches!(c, '"' | '\\' | '\n' | '\r' | '\t' | ';' | '#') && !c.is_control())
        && s.trim() == s;
    if can {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Encode `map[str,str]` phẳng thành INI tất định; khoá sai/NUL ⇒ `Err`.
pub fn encode(pairs: &[(String, String)]) -> Result<String, String> {
    let mut global: Vec<(&str, &str)> = Vec::new();
    let mut sections: Vec<(String, Vec<(&str, &str)>)> = Vec::new();
    for (k, v) in pairs {
        if v.contains('\0') {
            return Err(format!("giá trị của `{k}` chứa NUL"));
        }
        let (sec, key) = match k.rsplit_once('.') {
            Some((s, key)) => (Some(s), key),
            None => (None, k.as_str()),
        };
        if !hop_le_khoa(key) {
            return Err(format!("khoá `{k}` không hợp lệ (phần sau dấu chấm cuối)"));
        }
        match sec {
            None => global.push((k, v)),
            Some(s) => {
                if !hop_le_section(s) {
                    return Err(format!("section `{s}` của `{k}` không hợp lệ"));
                }
                match sections.iter_mut().find(|(x, _)| x == s) {
                    Some((_, ds)) => ds.push((k, v)),
                    None => sections.push((s.to_string(), vec![(k, v)])),
                }
            }
        }
    }
    global.sort_unstable_by(|a, b| a.0.cmp(b.0));
    sections.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    let mut out = String::new();
    for (k, v) in global {
        out.push_str(k);
        out.push('=');
        out.push_str(&quote(v));
        out.push('\n');
    }
    for (sec, mut ds) in sections {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push('[');
        out.push_str(&sec);
        out.push_str("]\n");
        ds.sort_unstable_by(|a, b| a.0.cmp(b.0));
        for (k, v) in ds {
            let key = k.rsplit_once('.').map(|(_, b)| b).unwrap_or(k);
            out.push_str(key);
            out.push('=');
            out.push_str(&quote(v));
            out.push('\n');
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cap(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    }

    #[test]
    fn parse_section_comment_quote_va_trung() {
        let src = "\u{feff}; đầu\nroot=1\n[a.b]\nx = hai ; chú thích\ny='giữ ; #'\nz=\"a\\nb\"\n[a]\nx=3\n";
        assert_eq!(
            parse(src).unwrap(),
            cap(&[
                ("root", "1"),
                ("a.b.x", "hai"),
                ("a.b.y", "giữ ; #"),
                ("a.b.z", "a\nb"),
                ("a.x", "3"),
            ])
        );
    }

    #[test]
    fn round_trip_encode_parse() {
        let pairs = cap(&[
            ("z", "1"),
            ("a.k", "có khoảng trắng"),
            ("a.q", "a;b"),
            ("m.n.x", "dòng\nmới"),
        ]);
        let s = encode(&pairs).unwrap();
        let lai = parse(&s).unwrap();
        assert_eq!(
            lai,
            cap(&[
                ("z", "1"),
                ("a.k", "có khoảng trắng"),
                ("a.q", "a;b"),
                ("m.n.x", "dòng\nmới"),
            ])
        );
        assert!(s.contains("[a]"), "{s}");
        assert!(s.contains("[m.n]"), "{s}");
    }

    #[test]
    fn st1459_gia_tri_mo_dau_nhay_don_va_nul() {
        // Giá trị bắt đầu bằng `'` (hoặc trùng ký tự đặc biệt) phải encode rồi parse lại được.
        for v in ["'x", "'", "'a b", "x'", "\"x", "a\nb", "a;b", "a#b"] {
            let pairs = cap(&[("a", v)]);
            let s = encode(&pairs).expect("encode được");
            let lai = parse(&s).unwrap_or_else(|e| panic!("parse lại {v:?} từ {s:?}: {e}"));
            assert_eq!(lai, pairs, "roundtrip {v:?} qua {s:?}");
        }
        // NUL bị từ chối ngay khi parse (khớp encode).
        assert!(parse("a = \"x\0y\"\n").unwrap_err().contains("NUL"));
        assert!(parse("a = x\0y\n").unwrap_err().contains("dòng 1"));
        assert!(parse("\n# c\0omment\n").unwrap_err().contains("dòng 2"));
    }

    #[test]
    fn loi_va_encode_sai() {
        assert!(parse("[a\nx=1").unwrap_err().contains("dòng 1"));
        assert!(parse("x").unwrap_err().contains("dòng 1"));
        assert!(parse("x@=1").unwrap_err().contains("khoá"));
        assert!(parse("x='chua dong").unwrap_err().contains("chưa đóng"));
        assert!(encode(&cap(&[("a..b", "1")]))
            .unwrap_err()
            .contains("không hợp lệ"));
        assert!(encode(&cap(&[("a.k", "x\0y")]))
            .unwrap_err()
            .contains("NUL"));
        assert!(parse("[a] # c\nk=1").is_ok());
        let p = parse("a=a#b ; ghi chu\nb=a;b # ghi chu\nc=http://x/#frag ; c\n").unwrap();
        assert_eq!(
            p,
            cap(&[("a", "a#b"), ("b", "a;b"), ("c", "http://x/#frag"),])
        );
    }
}
