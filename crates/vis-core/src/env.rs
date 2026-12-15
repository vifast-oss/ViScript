// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 140 (VD-538)** — parse `.env` (dotenv) thuần, 0 host.
//!
//! Hỗ trợ: dòng trống/comment `#`, tiền tố `export `, `KEY=VALUE`, value trần (bỏ comment
//! ` #…`), value trong `'…'` (nguyên văn) hoặc `"…"` (escape `\\ \" \n \r \t`), khoá
//! `[A-Za-z_][A-Za-z0-9_]*`. Khoá trùng ⇒ **last-wins**. Trả cặp theo thứ tự xuất hiện
//! (lần đầu) để dispatch dựng `map[str,str]` tất định.

/// Parse toàn bộ `src`; lỗi cú pháp ⇒ `Err` kèm số dòng (1-based).
pub fn parse_dotenv(src: &str) -> Result<Vec<(String, String)>, String> {
    // **ST-1063**: bỏ BOM UTF-8 đầu tệp (file `.env` từ Windows/Notepad) như INI/CSV.
    let src = src.strip_prefix('\u{feff}').unwrap_or(src);
    let mut out: Vec<(String, String)> = Vec::new();
    for (i, raw) in src.lines().enumerate() {
        let so = i + 1;
        let line = raw.trim_end_matches('\r').trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line
            .strip_prefix("export ")
            .map(str::trim_start)
            .unwrap_or(line);
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("dòng {so}: thiếu `=`"));
        };
        let key = k.trim();
        if !hop_le_khoa(key) {
            return Err(format!(
                "dòng {so}: khoá `{key}` không hợp lệ (chữ/số/_, bắt đầu chữ/_)"
            ));
        }
        let gia = doc_gia_tri(v.trim(), so)?;
        if let Some(slot) = out.iter_mut().find(|(x, _)| x == key) {
            slot.1 = gia;
        } else {
            out.push((key.to_string(), gia));
        }
    }
    Ok(out)
}

fn hop_le_khoa(s: &str) -> bool {
    let mut it = s.chars();
    match it.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    it.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn doc_gia_tri(v: &str, so: usize) -> Result<String, String> {
    let mut cs = v.chars();
    match cs.next() {
        Some('\'') => {
            let rest = &v[1..];
            let Some(end) = rest.find('\'') else {
                return Err(format!("dòng {so}: chuỗi `'…'` chưa đóng"));
            };
            if !rest[end + 1..].trim().is_empty() && !rest[end + 1..].trim_start().starts_with('#')
            {
                return Err(format!("dòng {so}: ký tự thừa sau chuỗi `'…'`"));
            }
            // Literal: không giải escape.
            Ok(rest[..end].to_string())
        }
        Some('"') => {
            let mut out = String::new();
            let mut it = v[1..].chars();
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
            let du = it.as_str();
            if !du.trim().is_empty() && !du.trim_start().starts_with('#') {
                return Err(format!("dòng {so}: ký tự thừa sau chuỗi `\"…\"`"));
            }
            Ok(out)
        }
        _ => {
            // Trần: comment bắt đầu bằng khoảng trắng rồi `#` (space hoặc tab).
            let mut out = v;
            let pos = v
                .char_indices()
                .find(|&(p, c)| {
                    c == '#' && p > 0 && matches!(v[..p].chars().next_back(), Some(' ' | '\t'))
                })
                .map(|(p, _)| p);
            if let Some(pos) = pos {
                out = &v[..pos];
            }
            Ok(out.trim().to_string())
        }
    }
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
    fn co_ban_comment_export_va_trung_khoa() {
        let src = "# đầu\n\nA=1\nB = hai # chú thích\nexport C='nguyên văn # giữ'\nB=2\n";
        assert_eq!(
            parse_dotenv(src).unwrap(),
            cap(&[("A", "1"), ("B", "2"), ("C", "nguyên văn # giữ")])
        );
    }

    #[test]
    fn nhay_kep_escape_va_rong() {
        let src = "A=\"a\\nb\\t\\\"c\\\\\"\nB=\nC=\n";
        assert_eq!(
            parse_dotenv(src).unwrap(),
            cap(&[("A", "a\nb\t\"c\\"), ("B", ""), ("C", "")])
        );
        assert_eq!(parse_dotenv("A=x=y").unwrap(), cap(&[("A", "x=y")]));
        assert_eq!(parse_dotenv("A=x\r\n").unwrap(), cap(&[("A", "x")]));
        assert_eq!(
            parse_dotenv("\u{feff}A=1\nB=x\t# ghi chu\nC=y # c\n").unwrap(),
            cap(&[("A", "1"), ("B", "x"), ("C", "y")])
        );
    }

    #[test]
    fn loi_cu_phap_co_dong() {
        assert!(parse_dotenv("KHONGCO").unwrap_err().contains("dòng 1"));
        assert!(parse_dotenv("1A=x").unwrap_err().contains("khoá"));
        assert!(parse_dotenv("A='chua dong")
            .unwrap_err()
            .contains("chưa đóng"));
        assert!(parse_dotenv("A=\"chua dong")
            .unwrap_err()
            .contains("chưa đóng"));
        assert!(parse_dotenv("A='x' thua").unwrap_err().contains("thừa"));
        assert!(parse_dotenv("A=\"x\" thua").unwrap_err().contains("thừa"));
        assert!(parse_dotenv("A=x\nB@=2").unwrap_err().contains("dòng 2"));
    }
}
