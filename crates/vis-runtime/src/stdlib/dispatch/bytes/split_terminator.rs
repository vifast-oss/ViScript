// SPDX-License-Identifier: MIT OR Apache-2.0
// ST-1544 (0.37-1/VD-1098/ADR-068): `bytes.split_terminator` — tách trái→phải theo khớp không
// chồng của `sep`, bỏ phần rỗng cuối khi `data` kết thúc bằng `sep` (như Rust
// `str::split_terminator` trên byte); `sep` rỗng theo bảng Rust; trần `MAX_LIST_ELEMS`.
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
    let len = data.len();
    let mut start = 0usize;
    let mut i = 0usize;
    while i + sep.len() <= len {
        if &data[i..i + sep.len()] == sep {
            if out.len() >= MAX_LIST_ELEMS {
                return Err(loi(
                    format!("`{name}`: kết quả quá lớn (> 10^7 phần tử)"),
                    span,
                ));
            }
            out.push(Value::Bytes(data[start..i].to_vec()));
            i += sep.len();
            start = i;
        } else {
            i += 1;
        }
    }
    if start < len {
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
