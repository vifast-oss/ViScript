// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 131 (VD-528)** — `std.bytes`: thao tác trên kiểu `bytes` thật
//! (`Value::Bytes(Vec<u8>)`), không phải `list[int]`.
//!
//! `slice` theo quy ước Python: nửa mở `[start, end)`, chỉ số âm tính từ cuối,
//! clamp vào `0..=len`; `start >= end` ⇒ rỗng. `to_str` giải mã UTF-8 **nghiêm ngặt**
//! (lỗi dữ liệu ⇒ `Err`, không lossy). `hex` chữ thường, không lỗi vì `bytes` luôn
//! chứa byte hợp lệ. `index_of` tìm **dãy con**; không thấy ⇒ `None`; mẫu rỗng ⇒ `Some(0)`.

use super::super::*;

fn bytes_arg<'a>(args: &'a [Value], i: usize, ten: &str) -> &'a [u8] {
    match &args[i] {
        Value::Bytes(b) => b,
        other => unreachable!(
            "`{ten}`: đối số {} đã được kiểm là bytes, được `{}`",
            i + 1,
            other.show()
        ),
    }
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::BytesLen => Ok(Value::Int(bytes_arg(args, 0, name).len() as i64)),
        StdId::BytesGet => {
            let bs = bytes_arg(args, 0, name);
            let Value::Int(i) = &args[1] else {
                unreachable!("`{name}`: đối số 2 đã được kiểm là int")
            };
            let v = if *i >= 0 {
                usize::try_from(*i)
                    .ok()
                    .and_then(|i| bs.get(i).copied())
                    .map(|b| Value::Int(b as i64))
            } else {
                None
            };
            Ok(Value::opt(v))
        }
        StdId::BytesSlice => {
            let bs = bytes_arg(args, 0, name);
            let Value::Int(start) = &args[1] else {
                unreachable!("`{name}`: đối số 2 đã được kiểm là int")
            };
            let Value::Int(end) = &args[2] else {
                unreachable!("`{name}`: đối số 3 đã được kiểm là int")
            };
            let start = chuan_hoa_chi_so(*start, bs.len());
            let end = chuan_hoa_chi_so(*end, bs.len());
            let out = if start < end {
                bs[start..end].to_vec()
            } else {
                Vec::new()
            };
            Ok(Value::Bytes(out))
        }
        // **VD-614 (ST-521c)**: nghịch đảo của `bytes.list`; là cầu `fs.read_bytes` (list[int])
        // → `bytes`. Phần tử ngoài `0..=255` là **lỗi dữ liệu** ⇒ `Err` (không trap, không cắt dở).
        StdId::BytesFromList => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let mut out = Vec::with_capacity(xs.len());
            for (i, v) in xs.iter().enumerate() {
                let Value::Int(n) = v else {
                    return Ok(err_std(
                        name,
                        format!(
                            "`{name}`: phần tử chỉ số {i} phải là `int`, được `{}`",
                            v.show()
                        ),
                    ));
                };
                if !(0..=255).contains(n) {
                    return Ok(err_std(
                        name,
                        format!("`{name}`: phần tử chỉ số {i} = {n} ngoài 0..=255"),
                    ));
                }
                out.push(*n as u8);
            }
            Ok(Value::ok(Value::Bytes(out)))
        }
        // **VD-619 (ST-525a)**: nghịch đảo `bytes.hex`; lỗi nêu vị trí byte 0-based,
        // dùng chung parser với `crypto.hex_decode` (một nguồn sự thật).
        StdId::BytesFromHex => {
            let Value::Str(s) = &args[0] else {
                unreachable!("`{name}`: đối số 1 đã được kiểm là str")
            };
            match super::crypto::hex_parse(s) {
                Ok(bs) => Ok(Value::ok(Value::Bytes(bs))),
                Err((pos, e)) => Ok(err_std(
                    name,
                    format!("`{name}`: {e} tại vị trí byte {pos}"),
                )),
            }
        }
        StdId::BytesConcat => {
            let a = bytes_arg(args, 0, name);
            let b = bytes_arg(args, 1, name);
            let tong = a.len().saturating_add(b.len());
            if tong > MAX_BYTES {
                return Err(loi(
                    format!("`{name}`: kết quả quá lớn ({tong} byte > 10^7)"),
                    span,
                ));
            }
            let mut out = Vec::with_capacity(tong);
            out.extend_from_slice(a);
            out.extend_from_slice(b);
            Ok(Value::Bytes(out))
        }
        StdId::BytesFromStr => {
            let Value::Str(s) = &args[0] else {
                unreachable!("`{name}`: đối số 1 đã được kiểm là str")
            };
            Ok(Value::Bytes(s.as_bytes().to_vec()))
        }
        StdId::BytesToStr => {
            let bs = bytes_arg(args, 0, name);
            match String::from_utf8(bs.to_vec()) {
                Ok(s) => Ok(Value::ok(Value::Str(s))),
                Err(e) => Ok(err_std(
                    name,
                    format!("`{name}`: dãy byte không phải UTF-8 hợp lệ ({e})"),
                )),
            }
        }
        StdId::BytesHex => {
            let bs = bytes_arg(args, 0, name);
            Ok(Value::Str(super::crypto::hex_lower(bs)))
        }
        StdId::BytesList => {
            let bs = bytes_arg(args, 0, name);
            Ok(Value::list(
                bs.iter().map(|&b| Value::Int(b as i64)).collect(),
            ))
        }
        StdId::BytesStartsWith => {
            let a = bytes_arg(args, 0, name);
            let b = bytes_arg(args, 1, name);
            Ok(Value::Bool(a.starts_with(b)))
        }
        StdId::BytesEndsWith => {
            let a = bytes_arg(args, 0, name);
            let b = bytes_arg(args, 1, name);
            Ok(Value::Bool(a.ends_with(b)))
        }
        StdId::BytesIndexOf => {
            let a = bytes_arg(args, 0, name);
            let b = bytes_arg(args, 1, name);
            let pos = if b.is_empty() {
                Some(0)
            } else {
                a.windows(b.len()).position(|w| w == b)
            };
            Ok(Value::opt(pos.map(|i| Value::Int(i as i64))))
        }
        // ST-1502 (0.23-1/VD-1070/ADR-054): tách theo mọi lần khớp không chồng (giữ phần rỗng);
        // `sep` rỗng ⇒ từng byte một như `str.split`; chặn trần danh sách để không phình RAM.
        StdId::BytesSplit => {
            let data = bytes_arg(args, 0, name);
            let sep = bytes_arg(args, 1, name);
            if sep.is_empty() {
                if data.len() > MAX_LIST_ELEMS {
                    return Err(loi(
                        format!("`{name}`: kết quả quá lớn ({} phần tử > 10^7)", data.len()),
                        span,
                    ));
                }
                return Ok(Value::list(
                    data.iter().map(|&b| Value::Bytes(vec![b])).collect(),
                ));
            }
            let mut out: Vec<Value> = Vec::new();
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
                    out.push(Value::Bytes(data[start..i].to_vec()));
                    i += sep.len();
                    start = i;
                } else {
                    i += 1;
                }
            }
            if out.len() >= MAX_LIST_ELEMS {
                return Err(loi(
                    format!("`{name}`: kết quả quá lớn (> 10^7 phần tử)"),
                    span,
                ));
            }
            out.push(Value::Bytes(data[start..].to_vec()));
            Ok(Value::list(out))
        }
        // ST-1502: thay mọi lần khớp không chồng trái→phải; `old` rỗng ⇒ chèn `new` tại mọi
        // biên byte (đầu/cuối, `len+1` lần) như `str.replace`; trần `MAX_BYTES` như `bytes.concat`.
        StdId::BytesReplace => {
            let data = bytes_arg(args, 0, name);
            let old = bytes_arg(args, 1, name);
            let new = bytes_arg(args, 2, name);
            let too_big = |n: usize| {
                Err(loi(
                    format!("`{name}`: kết quả quá lớn ({n} byte > 10^7)"),
                    span,
                ))
            };
            if old.is_empty() {
                let lan = data.len().saturating_add(1);
                let tong = data.len().saturating_add(lan.saturating_mul(new.len()));
                if tong > MAX_BYTES {
                    return too_big(tong);
                }
                let mut out = Vec::with_capacity(tong);
                out.extend_from_slice(new);
                for &b in data {
                    out.push(b);
                    out.extend_from_slice(new);
                }
                return Ok(Value::Bytes(out));
            }
            let mut lan = 0usize;
            let mut i = 0usize;
            while i + old.len() <= data.len() {
                if &data[i..i + old.len()] == old {
                    lan = lan.saturating_add(1);
                    i += old.len();
                } else {
                    i += 1;
                }
            }
            let giam = lan.saturating_mul(old.len());
            let tang = lan.saturating_mul(new.len());
            let tong = data.len().saturating_sub(giam).saturating_add(tang);
            if tong > MAX_BYTES {
                return too_big(tong);
            }
            let mut out = Vec::with_capacity(tong);
            let mut start = 0usize;
            let mut i = 0usize;
            while i + old.len() <= data.len() {
                if &data[i..i + old.len()] == old {
                    out.extend_from_slice(&data[start..i]);
                    out.extend_from_slice(new);
                    i += old.len();
                    start = i;
                } else {
                    i += 1;
                }
            }
            out.extend_from_slice(&data[start..]);
            Ok(Value::Bytes(out))
        }
        // ST-1505 (0.24-1/VD-1072/ADR-055): nối list[bytes] bằng sep; rỗng ⇒ b"", 1 phần ⇒ bản sao,
        // nhiều phần chèn sep; vượt MAX_BYTES ⇒ trap tài nguyên như bytes.concat; phần tử lạ ⇒ trap rõ.
        StdId::BytesJoin => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let sep = bytes_arg(args, 1, name);
            let mut tong = 0usize;
            for (i, x) in xs.iter().enumerate() {
                match x {
                    Value::Bytes(b) => tong = tong.saturating_add(b.len()),
                    other => {
                        return Err(loi(
                            format!(
                                "`{name}`: phần tử chỉ số {i} phải là `bytes`, được `{}`",
                                other.show()
                            ),
                            span,
                        ));
                    }
                }
            }
            if xs.len() > 1 {
                tong = tong.saturating_add(sep.len().saturating_mul(xs.len() - 1));
            }
            if tong > MAX_BYTES {
                return Err(loi(
                    format!("`{name}`: kết quả quá lớn ({tong} byte > 10^7)"),
                    span,
                ));
            }
            let mut out = Vec::with_capacity(tong);
            for (i, x) in xs.iter().enumerate() {
                if i > 0 {
                    out.extend_from_slice(sep);
                }
                let Value::Bytes(b) = x else {
                    unreachable!("đã kiểm phần tử bytes")
                };
                out.extend_from_slice(b);
            }
            Ok(Value::Bytes(out))
        }
        // ST-1505: tách lần khớp không chồng đầu tiên; sep rỗng ⇒ Some([b"", data]);
        // data rỗng + sep khác rỗng ⇒ None; không khớp ⇒ None (nghĩa Rust split_once).
        StdId::BytesSplitOnce => {
            let data = bytes_arg(args, 0, name);
            let sep = bytes_arg(args, 1, name);
            let found = if sep.is_empty() {
                Some(0)
            } else if data.is_empty() {
                None
            } else {
                data.windows(sep.len()).position(|w| w == sep)
            };
            let val = match found {
                Some(pos) => Value::opt(Some(Value::list(vec![
                    Value::Bytes(data[..pos].to_vec()),
                    Value::Bytes(data[pos + sep.len()..].to_vec()),
                ]))),
                None => Value::none(),
            };
            Ok(val)
        }
        // ST-1505: tách lần khớp không chồng cuối cùng; sep rỗng ⇒ Some([data, b""]);
        // data rỗng + sep khác rỗng ⇒ None; không khớp ⇒ None (nghĩa Rust rsplit_once).
        StdId::BytesRsplitOnce => {
            let data = bytes_arg(args, 0, name);
            let sep = bytes_arg(args, 1, name);
            let found = if sep.is_empty() {
                Some(data.len())
            } else if data.is_empty() {
                None
            } else {
                data.windows(sep.len()).rposition(|w| w == sep)
            };
            let val = match found {
                Some(pos) => Value::opt(Some(Value::list(vec![
                    Value::Bytes(data[..pos].to_vec()),
                    Value::Bytes(data[pos + sep.len()..].to_vec()),
                ]))),
                None => Value::none(),
            };
            Ok(val)
        }
        // ST-1508 (0.25-1/VD-1074/ADR-056): tách phải→trái trả thứ tự ngược; không khớp/sep dài
        // hơn data ⇒ [data]; data rỗng + sep khác rỗng ⇒ [b""]; sep rỗng theo nghĩa Rust rsplit.
        StdId::BytesRsplit => {
            let data = bytes_arg(args, 0, name);
            let sep = bytes_arg(args, 1, name);
            if sep.is_empty() {
                let n = data.len().saturating_add(2);
                if n > MAX_LIST_ELEMS {
                    return Err(loi(
                        format!("`{name}`: kết quả quá lớn ({n} phần tử > 10^7)"),
                        span,
                    ));
                }
                let mut out: Vec<Value> = Vec::with_capacity(n);
                out.push(Value::Bytes(Vec::new()));
                for &b in data.iter().rev() {
                    out.push(Value::Bytes(vec![b]));
                }
                out.push(Value::Bytes(Vec::new()));
                return Ok(Value::list(out));
            }
            let mut out: Vec<Value> = Vec::new();
            let mut end = data.len();
            let mut i = data.len();
            while i >= sep.len() {
                if &data[i - sep.len()..i] == sep {
                    if out.len() >= MAX_LIST_ELEMS {
                        return Err(loi(
                            format!("`{name}`: kết quả quá lớn (> 10^7 phần tử)"),
                            span,
                        ));
                    }
                    out.push(Value::Bytes(data[i..end].to_vec()));
                    end = i - sep.len();
                    i = end;
                } else {
                    i -= 1;
                }
            }
            if out.len() >= MAX_LIST_ELEMS {
                return Err(loi(
                    format!("`{name}`: kết quả quá lớn (> 10^7 phần tử)"),
                    span,
                ));
            }
            out.push(Value::Bytes(data[..end].to_vec()));
            Ok(Value::list(out))
        }
        // ST-1508: thay lần khớp không chồng đầu tiên; old rỗng ⇒ chèn new đầu (new + data);
        // không khớp ⇒ nguyên data; vượt MAX_BYTES ⇒ trap tài nguyên như bytes.concat.
        StdId::BytesReplaceFirst => {
            let data = bytes_arg(args, 0, name);
            let old = bytes_arg(args, 1, name);
            let new = bytes_arg(args, 2, name);
            let too_big = |n: usize| {
                Err(loi(
                    format!("`{name}`: kết quả quá lớn ({n} byte > 10^7)"),
                    span,
                ))
            };
            if old.is_empty() {
                let tong = data.len().saturating_add(new.len());
                if tong > MAX_BYTES {
                    return too_big(tong);
                }
                let mut out = Vec::with_capacity(tong);
                out.extend_from_slice(new);
                out.extend_from_slice(data);
                return Ok(Value::Bytes(out));
            }
            let Some(pos) = data.windows(old.len()).position(|w| w == old) else {
                return Ok(Value::Bytes(data.to_vec()));
            };
            let tong = data
                .len()
                .saturating_sub(old.len())
                .saturating_add(new.len());
            if tong > MAX_BYTES {
                return too_big(tong);
            }
            let mut out = Vec::with_capacity(tong);
            out.extend_from_slice(&data[..pos]);
            out.extend_from_slice(new);
            out.extend_from_slice(&data[pos + old.len()..]);
            Ok(Value::Bytes(out))
        }
        // ST-1508: thay lần khớp không chồng cuối cùng; old rỗng ⇒ nối new cuối (data + new);
        // không khớp ⇒ nguyên data; vượt MAX_BYTES ⇒ trap tài nguyên.
        StdId::BytesReplaceLast => {
            let data = bytes_arg(args, 0, name);
            let old = bytes_arg(args, 1, name);
            let new = bytes_arg(args, 2, name);
            let too_big = |n: usize| {
                Err(loi(
                    format!("`{name}`: kết quả quá lớn ({n} byte > 10^7)"),
                    span,
                ))
            };
            if old.is_empty() {
                let tong = data.len().saturating_add(new.len());
                if tong > MAX_BYTES {
                    return too_big(tong);
                }
                let mut out = Vec::with_capacity(tong);
                out.extend_from_slice(data);
                out.extend_from_slice(new);
                return Ok(Value::Bytes(out));
            }
            let Some(pos) = data.windows(old.len()).rposition(|w| w == old) else {
                return Ok(Value::Bytes(data.to_vec()));
            };
            let tong = data
                .len()
                .saturating_sub(old.len())
                .saturating_add(new.len());
            if tong > MAX_BYTES {
                return too_big(tong);
            }
            let mut out = Vec::with_capacity(tong);
            out.extend_from_slice(&data[..pos]);
            out.extend_from_slice(new);
            out.extend_from_slice(&data[pos + old.len()..]);
            Ok(Value::Bytes(out))
        }
        StdId::BytesReadU16Le
        | StdId::BytesReadU16Be
        | StdId::BytesReadU32Le
        | StdId::BytesReadU32Be
        | StdId::BytesReadU64Le
        | StdId::BytesReadU64Be => {
            let bs = bytes_arg(args, 0, name);
            let Value::Int(off) = &args[1] else {
                unreachable!("`{name}`: đối số 2 đã được kiểm là int")
            };
            let width = match id {
                StdId::BytesReadU16Le | StdId::BytesReadU16Be => 2,
                StdId::BytesReadU32Le | StdId::BytesReadU32Be => 4,
                _ => 8,
            };
            let Some(start) = usize::try_from(*off).ok() else {
                return Ok(Value::none());
            };
            let Some(end) = start.checked_add(width) else {
                return Ok(Value::none());
            };
            if end > bs.len() {
                return Ok(Value::none());
            }
            let w = &bs[start..end];
            let v: i64 = match id {
                StdId::BytesReadU16Le => u16::from_le_bytes([w[0], w[1]]) as i64,
                StdId::BytesReadU16Be => u16::from_be_bytes([w[0], w[1]]) as i64,
                StdId::BytesReadU32Le => u32::from_le_bytes([w[0], w[1], w[2], w[3]]) as i64,
                StdId::BytesReadU32Be => u32::from_be_bytes([w[0], w[1], w[2], w[3]]) as i64,
                StdId::BytesReadU64Le => {
                    u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]) as i64
                }
                _ => u64::from_be_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]) as i64,
            };
            Ok(Value::opt(Some(Value::Int(v))))
        }
        StdId::BytesWriteU16Le
        | StdId::BytesWriteU16Be
        | StdId::BytesWriteU32Le
        | StdId::BytesWriteU32Be
        | StdId::BytesWriteU64Le
        | StdId::BytesWriteU64Be => {
            let bs = bytes_arg(args, 0, name);
            let Value::Int(off) = &args[1] else {
                unreachable!("`{name}`: đối số 2 đã được kiểm là int")
            };
            let Value::Int(v) = &args[2] else {
                unreachable!("`{name}`: đối số 3 đã được kiểm là int")
            };
            let width = match id {
                StdId::BytesWriteU16Le | StdId::BytesWriteU16Be => 2,
                StdId::BytesWriteU32Le | StdId::BytesWriteU32Be => 4,
                _ => 8,
            };
            let err = |msg: String| Ok(err_std(name, msg));
            let Some(start) = usize::try_from(*off).ok() else {
                return err(format!("`{name}`: offset {off} âm/ngoài miền"));
            };
            let Some(end) = start.checked_add(width) else {
                return err(format!("`{name}`: offset {off} tràn"));
            };
            if end > bs.len() {
                return err(format!(
                    "`{name}`: vượt biên (offset {off}, rộng {width}, dài {})",
                    bs.len()
                ));
            }
            let mut out = bs.to_vec();
            match id {
                StdId::BytesWriteU16Le | StdId::BytesWriteU16Be => {
                    let Ok(n) = u16::try_from(*v) else {
                        return err(format!("`{name}`: giá trị {v} ngoài 0..=65535"));
                    };
                    let w = if matches!(id, StdId::BytesWriteU16Le) {
                        n.to_le_bytes()
                    } else {
                        n.to_be_bytes()
                    };
                    out[start..end].copy_from_slice(&w);
                }
                StdId::BytesWriteU32Le | StdId::BytesWriteU32Be => {
                    let Ok(n) = u32::try_from(*v) else {
                        return err(format!("`{name}`: giá trị {v} ngoài 0..=4294967295"));
                    };
                    let w = if matches!(id, StdId::BytesWriteU32Le) {
                        n.to_le_bytes()
                    } else {
                        n.to_be_bytes()
                    };
                    out[start..end].copy_from_slice(&w);
                }
                _ => {
                    // **ST-1137**: Value::Int âm không được bọc thành u64 khổng lồ; đồng bộ
                    // với u16/u32 ở trên (trả Err dữ liệu ngoài miền).
                    let Ok(n) = u64::try_from(*v) else {
                        return err(format!("`{name}`: giá trị {v} ngoài miền không âm (u64)"));
                    };
                    let w = if matches!(id, StdId::BytesWriteU64Le) {
                        n.to_le_bytes()
                    } else {
                        n.to_be_bytes()
                    };
                    out[start..end].copy_from_slice(&w);
                }
            }
            Ok(Value::ok(Value::Bytes(out)))
        }
        _ => unreachable!("dispatch::bytes::goi chỉ nhận StdId::Bytes*"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bang(a: Value, b: Value) {
        assert!(a.eq_value(&b), "{} != {}", a.show(), b.show());
    }

    fn goi1(id: StdId, a: Value) -> Value {
        goi(id, &[a], Span::new(0, 0)).unwrap()
    }

    fn goi2(id: StdId, a: Value, b: Value) -> Value {
        goi(id, &[a, b], Span::new(0, 0)).unwrap()
    }

    #[test]
    fn len_from_str_va_list() {
        bang(goi1(StdId::BytesLen, Value::Bytes(vec![])), Value::Int(0));
        bang(
            goi1(StdId::BytesFromStr, Value::Str("a😀".into())),
            Value::Bytes(vec![97, 240, 159, 152, 128]),
        );
        bang(
            goi1(StdId::BytesList, Value::Bytes(vec![0, 255])),
            Value::list(vec![Value::Int(0), Value::Int(255)]),
        );
    }

    #[test]
    fn slice_bien_am_va_clamp() {
        let b = || Value::Bytes(vec![1, 2, 3, 4]);
        bang(
            goi(
                StdId::BytesSlice,
                &[b(), Value::Int(1), Value::Int(3)],
                Span::new(0, 0),
            )
            .unwrap(),
            Value::Bytes(vec![2, 3]),
        );
        bang(
            goi(
                StdId::BytesSlice,
                &[b(), Value::Int(-2), Value::Int(4)],
                Span::new(0, 0),
            )
            .unwrap(),
            Value::Bytes(vec![3, 4]),
        );
        bang(
            goi(
                StdId::BytesSlice,
                &[b(), Value::Int(2), Value::Int(1)],
                Span::new(0, 0),
            )
            .unwrap(),
            Value::Bytes(vec![]),
        );
        bang(
            goi(
                StdId::BytesSlice,
                &[b(), Value::Int(-10), Value::Int(99)],
                Span::new(0, 0),
            )
            .unwrap(),
            Value::Bytes(vec![1, 2, 3, 4]),
        );
    }

    #[test]
    fn from_hex_va_vi_tri_loi() {
        // `bytes.from_hex` trả Result; so khớp cụ thể qua `eq_value`.
        bang(
            goi1(StdId::BytesFromHex, Value::Str("00ffAB".into())),
            Value::ok(Value::Bytes(vec![0x00, 0xff, 0xab])),
        );
        let err = goi1(StdId::BytesFromHex, Value::Str("0g".into()));
        let Value::Enum(e) = &err else {
            panic!("phải trả Result: {}", err.show());
        };
        assert_eq!(e.variant, "Err");
        assert!(
            e.args[0].show().contains("vị trí byte 1"),
            "{}",
            e.args[0].show()
        );
        // Parser dùng chung: độ dài lẻ, vị trí ký tự lạ, chuỗi rỗng.
        let parse = super::super::crypto::hex_parse;
        assert!(parse("0").is_err());
        assert_eq!(parse("0g").unwrap_err().0, 1);
        assert_eq!(parse("g0").unwrap_err().0, 0);
        assert!(parse("").unwrap().is_empty());
        assert_eq!(parse("00ffAB").unwrap(), vec![0x00, 0xff, 0xab]);
    }

    #[test]
    fn concat_hex_to_str() {
        bang(
            goi2(
                StdId::BytesConcat,
                Value::Bytes(vec![1, 2]),
                Value::Bytes(vec![3]),
            ),
            Value::Bytes(vec![1, 2, 3]),
        );
        bang(
            goi1(StdId::BytesHex, Value::Bytes(vec![0, 15, 255])),
            Value::Str("000fff".into()),
        );
        bang(
            goi1(StdId::BytesToStr, Value::Bytes(vec![240, 159, 152, 128])),
            Value::ok(Value::Str("😀".into())),
        );
        assert!(matches!(
            goi1(StdId::BytesToStr, Value::Bytes(vec![255])),
            Value::Enum(_)
        ));
    }

    #[test]
    fn st975_bytes_get_bien() {
        let b = || Value::Bytes(b"abc".to_vec());
        bang(
            goi2(StdId::BytesGet, b(), Value::Int(0)),
            Value::some(Value::Int(97)),
        );
        bang(
            goi2(StdId::BytesGet, b(), Value::Int(2)),
            Value::some(Value::Int(99)),
        );
        bang(goi2(StdId::BytesGet, b(), Value::Int(3)), Value::none());
        bang(goi2(StdId::BytesGet, b(), Value::Int(-1)), Value::none());
        bang(
            goi2(StdId::BytesGet, Value::Bytes(vec![]), Value::Int(0)),
            Value::none(),
        );
    }

    #[test]
    fn st1137_write_u64_tu_choi_gia_tri_am() {
        let arg = |v: i64, id: StdId| {
            goi(
                id,
                &[Value::Bytes(vec![0; 8]), Value::Int(0), Value::Int(v)],
                Span::new(0, 0),
            )
            .unwrap()
        };
        for id in [StdId::BytesWriteU64Le, StdId::BytesWriteU64Be] {
            let Value::Enum(e) = arg(-1, id) else {
                panic!("âm phải trả Err");
            };
            assert_eq!(e.variant, "Err");
            let ok = arg(1, id);
            let Value::Enum(eo) = &ok else {
                panic!("dương phải trả Ok");
            };
            assert_eq!(eo.variant, "Ok");
        }
    }

    #[test]
    fn starts_ends_index_of() {
        let a = || Value::Bytes(vec![1, 2, 1, 2]);
        bang(
            goi2(StdId::BytesStartsWith, a(), Value::Bytes(vec![1, 2])),
            Value::Bool(true),
        );
        bang(
            goi2(StdId::BytesEndsWith, a(), Value::Bytes(vec![1, 2])),
            Value::Bool(true),
        );
        bang(
            goi2(StdId::BytesIndexOf, a(), Value::Bytes(vec![1, 2])),
            Value::opt(Some(Value::Int(0))),
        );
        bang(
            goi2(StdId::BytesIndexOf, a(), Value::Bytes(vec![])),
            Value::opt(Some(Value::Int(0))),
        );
        bang(
            goi2(StdId::BytesIndexOf, a(), Value::Bytes(vec![9])),
            Value::none(),
        );
    }
    #[test]
    fn st1189_from_list_phan_tu_khong_phai_int_la_err() {
        let v = goi1(
            StdId::BytesFromList,
            Value::list(vec![Value::Int(1), Value::Str("x".into())]),
        );
        match v {
            Value::Enum(e) if e.variant == "Err" => {
                let msg = e.args[0].show();
                assert!(msg.contains("phần tử chỉ số 1"), "{msg}");
            }
            other => panic!("cần Err, được {other:?}"),
        }
    }
    #[test]
    fn st1502_split_replace_bytes() {
        let hex_list = |v: Value| match v {
            Value::List(xs) => xs
                .iter()
                .map(|x| match x {
                    Value::Bytes(b) => super::super::crypto::hex_lower(b),
                    other => panic!("cần bytes, được {other:?}"),
                })
                .collect::<Vec<_>>(),
            other => panic!("cần list, được {other:?}"),
        };
        let split = |data: &[u8], sep: &[u8]| {
            hex_list(goi2(
                StdId::BytesSplit,
                Value::Bytes(data.to_vec()),
                Value::Bytes(sep.to_vec()),
            ))
        };
        let replace = |data: &[u8], old: &[u8], new: &[u8]| match goi(
            StdId::BytesReplace,
            &[
                Value::Bytes(data.to_vec()),
                Value::Bytes(old.to_vec()),
                Value::Bytes(new.to_vec()),
            ],
            Span::new(0, 0),
        )
        .unwrap()
        {
            Value::Bytes(b) => super::super::crypto::hex_lower(&b),
            other => panic!("cần bytes, được {other:?}"),
        };
        // Nhị phân có 0x00/0xFF, phần rỗng, dấu đầu/cuối, không khớp, sep rỗng.
        assert_eq!(
            split(&[0x61, 0x00, 0x2c, 0x2c, 0x62, 0xff, 0x2c, 0x61], b","),
            vec!["6100", "", "62ff", "61"]
        );
        assert_eq!(split(b"a,,b", b","), vec!["61", "", "62"]);
        assert_eq!(split(b"aa", b"a"), vec!["", "", ""]);
        assert_eq!(split(b"", b","), vec![""]);
        assert_eq!(split(b"abc", b"zz"), vec!["616263"]);
        assert_eq!(split(b"abc", b""), vec!["61", "62", "63"]);
        assert_eq!(split(b"", b""), Vec::<String>::new());
        assert_eq!(split(b"aaaa", b"aa"), vec!["", "", ""]);
        // Thay nhị phân, chồng lấn, không khớp, old rỗng (chèn tại mọi biên byte).
        assert_eq!(
            replace(
                &[0x61, 0x00, 0x2c, 0x2c, 0x62, 0xff, 0x2c, 0x61],
                b",,",
                b"XX"
            ),
            "6100585862ff2c61"
        );
        assert_eq!(replace(b"aaa", b"aa", b"b"), "6261");
        assert_eq!(replace(b"ab", b"z", b"Y"), "6162");
        assert_eq!(replace(b"ab", b"", b"-"), "2d612d622d");
        assert_eq!(replace(b"", b"", b"-"), "2d");
    }
    #[test]
    fn st1505_join_split_once_rsplit_once() {
        let hex_list = |v: Value| match v {
            Value::List(xs) => xs
                .iter()
                .map(|x| match x {
                    Value::Bytes(b) => super::super::crypto::hex_lower(b),
                    other => panic!("cần bytes, được {other:?}"),
                })
                .collect::<Vec<_>>(),
            other => panic!("cần list, được {other:?}"),
        };
        let join = |parts: Vec<Vec<u8>>, sep: &[u8]| {
            let list = Value::list(parts.into_iter().map(Value::Bytes).collect());
            match goi2(StdId::BytesJoin, list, Value::Bytes(sep.to_vec())) {
                Value::Bytes(b) => super::super::crypto::hex_lower(&b),
                other => panic!("join phải trả bytes: {other:?}"),
            }
        };
        let opt_parts = |v: Value| match v {
            Value::Enum(e) if e.variant == "Some" => Some(hex_list(e.args[0].clone())),
            Value::Enum(e) if e.variant == "None" => None,
            other => panic!("cần Option: {other:?}"),
        };
        let split_once = |data: &[u8], sep: &[u8]| {
            opt_parts(goi2(
                StdId::BytesSplitOnce,
                Value::Bytes(data.to_vec()),
                Value::Bytes(sep.to_vec()),
            ))
        };
        let rsplit_once = |data: &[u8], sep: &[u8]| {
            opt_parts(goi2(
                StdId::BytesRsplitOnce,
                Value::Bytes(data.to_vec()),
                Value::Bytes(sep.to_vec()),
            ))
        };
        assert_eq!(join(vec![], b","), "");
        assert_eq!(join(vec![b"".to_vec()], b","), "");
        assert_eq!(join(vec![b"ab".to_vec()], b","), "6162");
        assert_eq!(
            join(
                vec![vec![0x00, 0xff], vec![], vec![0x2c, 0x2c]],
                b"\x00\xff"
            ),
            "00ff00ff00ff2c2c"
        );
        let bad = goi(
            StdId::BytesJoin,
            &[Value::list(vec![Value::Int(1)]), Value::Bytes(Vec::new())],
            Span::new(0, 0),
        );
        assert!(bad.is_err(), "phần tử không phải bytes phải trap");
        let big = vec![b'a'; 5_000_001];
        let over = goi(
            StdId::BytesJoin,
            &[
                Value::list(vec![Value::Bytes(big.clone()), Value::Bytes(big)]),
                Value::Bytes(vec![b',']),
            ],
            Span::new(0, 0),
        );
        assert!(over.is_err(), "vượt MAX_BYTES phải trap");
        assert_eq!(
            split_once(b"a,,b,,c", b",,"),
            Some(vec!["61".into(), "622c2c63".into()])
        );
        assert_eq!(
            split_once(b"abc", b"a"),
            Some(vec!["".into(), "6263".into()])
        );
        assert_eq!(
            split_once(b"abc", b"c"),
            Some(vec!["6162".into(), "".into()])
        );
        assert_eq!(split_once(b"abc", b"x"), None);
        assert_eq!(split_once(b"", b","), None);
        assert_eq!(
            split_once(b"abc", b""),
            Some(vec!["".into(), "616263".into()])
        );
        assert_eq!(split_once(b"", b""), Some(vec!["".into(), "".into()]));
        assert_eq!(
            split_once(b"aaa", b"aa"),
            Some(vec!["".into(), "61".into()])
        );
        assert_eq!(
            rsplit_once(b"a,,b,,c", b",,"),
            Some(vec!["612c2c62".into(), "63".into()])
        );
        assert_eq!(
            rsplit_once(b"abc", b""),
            Some(vec!["616263".into(), "".into()])
        );
        assert_eq!(rsplit_once(b"", b""), Some(vec!["".into(), "".into()]));
        assert_eq!(rsplit_once(b"", b","), None);
        assert_eq!(rsplit_once(b"abc", b"x"), None);
        assert_eq!(
            rsplit_once(b"a,b,c", b","),
            Some(vec!["612c62".into(), "63".into()])
        );
    }
    #[test]
    fn st1508_rsplit_replace_first_last() {
        let hex_list = |v: Value| match v {
            Value::List(xs) => xs
                .iter()
                .map(|x| match x {
                    Value::Bytes(b) => super::super::crypto::hex_lower(b),
                    other => panic!("cần bytes, được {other:?}"),
                })
                .collect::<Vec<_>>(),
            other => panic!("cần list, được {other:?}"),
        };
        let rsplit = |data: &[u8], sep: &[u8]| {
            hex_list(goi2(
                StdId::BytesRsplit,
                Value::Bytes(data.to_vec()),
                Value::Bytes(sep.to_vec()),
            ))
        };
        let rep = |id: StdId, data: &[u8], old: &[u8], new: &[u8]| match goi(
            id,
            &[
                Value::Bytes(data.to_vec()),
                Value::Bytes(old.to_vec()),
                Value::Bytes(new.to_vec()),
            ],
            Span::new(0, 0),
        )
        .unwrap()
        {
            Value::Bytes(b) => super::super::crypto::hex_lower(&b),
            other => panic!("cần bytes, được {other:?}"),
        };
        assert_eq!(rsplit(b"a,b,c", b","), vec!["63", "62", "61"]);
        assert_eq!(rsplit(b"a,b,", b","), vec!["", "62", "61"]);
        assert_eq!(rsplit(b",a", b","), vec!["61", ""]);
        assert_eq!(rsplit(b"a,,b", b","), vec!["62", "", "61"]);
        assert_eq!(rsplit(b"abc", b"x"), vec!["616263"]);
        assert_eq!(rsplit(b"abc", b"abcd"), vec!["616263"]);
        assert_eq!(rsplit(b"", b","), vec![""]);
        assert_eq!(rsplit(b"aaa", b"aa"), vec!["", "61"]);
        assert_eq!(rsplit(b"abab", b"aba"), vec!["62", ""]);
        assert_eq!(rsplit(b"abc", b""), vec!["", "63", "62", "61", ""]);
        assert_eq!(rsplit(b"", b""), vec!["", ""]);
        assert_eq!(rsplit(b"a", b""), vec!["", "61", ""]);
        assert_eq!(rsplit(&[0x00, 0xff, 0x00], &[0x00]), vec!["", "ff", ""]);
        // replace_first / replace_last.
        assert_eq!(
            rep(StdId::BytesReplaceFirst, b"banana", b"na", b"X"),
            "6261586e61"
        );
        assert_eq!(
            rep(StdId::BytesReplaceLast, b"banana", b"na", b"X"),
            "62616e6158"
        );
        assert_eq!(rep(StdId::BytesReplaceFirst, b"abc", b"z", b"X"), "616263");
        assert_eq!(rep(StdId::BytesReplaceLast, b"abc", b"z", b"X"), "616263");
        assert_eq!(rep(StdId::BytesReplaceFirst, b"abc", b"", b"-"), "2d616263");
        assert_eq!(rep(StdId::BytesReplaceFirst, b"", b"", b"-"), "2d");
        assert_eq!(rep(StdId::BytesReplaceLast, b"abc", b"", b"-"), "6162632d");
        assert_eq!(rep(StdId::BytesReplaceLast, b"", b"", b"-"), "2d");
        assert_eq!(rep(StdId::BytesReplaceFirst, b"aaa", b"aa", b"b"), "6261");
        assert_eq!(rep(StdId::BytesReplaceLast, b"aaa", b"aa", b"b"), "6162");
        // trần MAX_BYTES ⇒ trap.
        let big = vec![b'a'; 5_000_001];
        let over = |id: StdId| {
            goi(
                id,
                &[
                    Value::Bytes(big.clone()),
                    Value::Bytes(Vec::new()),
                    Value::Bytes(big.clone()),
                ],
                Span::new(0, 0),
            )
            .is_err()
        };
        assert!(over(StdId::BytesReplaceFirst));
        assert!(over(StdId::BytesReplaceLast));
    }
}
