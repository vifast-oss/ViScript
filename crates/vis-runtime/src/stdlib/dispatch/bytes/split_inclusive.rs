// SPDX-License-Identifier: MIT OR Apache-2.0
// ST-1541 (0.36-1/VD-1096/ADR-067): `bytes.split_inclusive` — tách trái→phải theo khớp không
// chồng, mỗi phần gồm cả `sep` ở cuối (trừ phần cuối còn lại); `sep` rỗng theo bảng Rust
// `str::split_inclusive` trên byte; vượt `MAX_LIST_ELEMS` ⇒ trap tài nguyên như `bytes.split`.
use super::*;

pub(super) fn goi(name: &str, data: &[u8], sep: &[u8], span: Span) -> R<Value> {
    let mut out: Vec<Value> = Vec::new();
    if sep.is_empty() {
        let n = data.len().saturating_add(1);
        if n > MAX_LIST_ELEMS {
            return Err(loi(
                format!("`{name}`: kết quả quá lớn ({n} phần tử > 10^7)"),
                span,
            ));
        }
        out.push(Value::Bytes(Vec::new()));
        for &b in data {
            out.push(Value::Bytes(vec![b]));
        }
        return Ok(Value::list(out));
    }
    let mut start = 0usize;
    let mut i = 0usize;
    while i + sep.len() <= data.len() {
        if &data[i..i + sep.len()] == sep {
            if out.len() >= MAX_LIST_ELEMS {
                return Err(loi(
                    format!("`{name}`: kết quả quá lớn (> 10^7 phần tử)"),
                    span,
                ));
            }
            i += sep.len();
            out.push(Value::Bytes(data[start..i].to_vec()));
            start = i;
        } else {
            i += 1;
        }
    }
    if start < data.len() {
        if out.len() >= MAX_LIST_ELEMS {
            return Err(loi(
                format!("`{name}`: kết quả quá lớn (> 10^7 phần tử)"),
                span,
            ));
        }
        out.push(Value::Bytes(data[start..].to_vec()));
    }
    Ok(Value::list(out))
}
