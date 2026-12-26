// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 131 (VD-528)** — `std.bytes`: thao tác trên kiểu `bytes` thật (`Value::Bytes(Vec<u8>)`). `slice` kiểu Python nửa mở `[start, end)`, clamp `0..=len`; `to_str` UTF-8 nghiêm ngặt; `hex` chữ thường.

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
        // **VD-614 (ST-521c)**: nghịch đảo của `bytes.list`; là cầu `fs.read_bytes` (list[int]) → `bytes`. Phần tử ngoài `0..=255` là **lỗi dữ liệu** ⇒ `Err` (không trap, không cắt dở).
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
        // **VD-619 (ST-525a)**: nghịch đảo `bytes.hex`; lỗi nêu vị trí byte 0-based, dùng chung parser với `crypto.hex_decode` (một nguồn sự thật).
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
        // ST-1502 (0.23-1/VD-1070/ADR-054): tách theo mọi lần khớp không chồng (giữ phần rỗng); `sep` rỗng ⇒ từng byte một như `str.split`; chặn trần danh sách để không phình RAM.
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
        // ST-1502: thay mọi lần khớp không chồng trái→phải; `old` rỗng ⇒ chèn `new` tại mọi biên byte (đầu/cuối, `len+1` lần) như `str.replace`; trần `MAX_BYTES` như `bytes.concat`.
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
        // ST-1505 (0.24-1/VD-1072/ADR-055): nối list[bytes] bằng sep; rỗng ⇒ b"", 1 phần ⇒ bản sao, nhiều phần chèn sep; vượt MAX_BYTES ⇒ trap tài nguyên như bytes.concat; phần tử lạ ⇒ trap rõ.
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
        // ST-1505: tách lần khớp không chồng đầu tiên; sep rỗng ⇒ Some([b"", data]); data rỗng + sep khác rỗng ⇒ None; không khớp ⇒ None (nghĩa Rust split_once).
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
        // ST-1505: tách lần khớp không chồng cuối cùng; sep rỗng ⇒ Some([data, b""]); data rỗng + sep khác rỗng ⇒ None; không khớp ⇒ None (nghĩa Rust rsplit_once).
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
        // ST-1508 (0.25-1/VD-1074/ADR-056): tách phải→trái trả thứ tự ngược; không khớp/sep dài hơn data ⇒ [data]; data rỗng + sep khác rỗng ⇒ [b""]; sep rỗng theo nghĩa Rust rsplit.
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
        // ST-1508: thay lần khớp không chồng đầu tiên; old rỗng ⇒ chèn new đầu (new + data); không khớp ⇒ nguyên data; vượt MAX_BYTES ⇒ trap tài nguyên như bytes.concat.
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
        // ST-1508: thay lần khớp không chồng cuối cùng; old rỗng ⇒ nối new cuối (data + new); không khớp ⇒ nguyên data; vượt MAX_BYTES ⇒ trap tài nguyên.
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
        // ST-1511 (0.26-1/VD-1076/ADR-057): cắt đầu/cuối theo tập byte `cutset` (bảng tra 256 byte, tuyến tính; cutset rỗng ⇒ nguyên data; mọi byte thuộc tập ⇒ b"").
        StdId::BytesTrim | StdId::BytesTrimStart | StdId::BytesTrimEnd => {
            let data = bytes_arg(args, 0, name);
            let cutset = bytes_arg(args, 1, name);
            let mut trong = [false; 256];
            for &b in cutset {
                trong[b as usize] = true;
            }
            let mut start = 0usize;
            let mut end = data.len();
            if matches!(id, StdId::BytesTrim | StdId::BytesTrimStart) {
                while start < data.len() && trong[data[start] as usize] {
                    start += 1;
                }
            }
            if matches!(id, StdId::BytesTrim | StdId::BytesTrimEnd) {
                while end > start && trong[data[end - 1] as usize] {
                    end -= 1;
                }
            }
            Ok(Value::Bytes(data[start..end].to_vec()))
        }
        // ST-1514 (0.27-1/VD-1078/ADR-058): tìm kiếm trên bytes — `last_index_of`, `contains`, `count` (không chồng trái→phải; needle rỗng ⇒ len+1); không cấp phát, nhị phân thật kể cả 0x00/0xFF.
        StdId::BytesLastIndexOf => {
            let data = bytes_arg(args, 0, name);
            let needle = bytes_arg(args, 1, name);
            let pos = if needle.is_empty() {
                Some(data.len())
            } else if needle.len() > data.len() {
                None
            } else {
                data.windows(needle.len()).rposition(|w| w == needle)
            };
            Ok(Value::opt(pos.map(|i| Value::Int(i as i64))))
        }
        StdId::BytesContains => {
            let data = bytes_arg(args, 0, name);
            let needle = bytes_arg(args, 1, name);
            let ok = needle.is_empty()
                || (needle.len() <= data.len() && data.windows(needle.len()).any(|w| w == needle));
            Ok(Value::Bool(ok))
        }
        StdId::BytesCount => {
            let data = bytes_arg(args, 0, name);
            let needle = bytes_arg(args, 1, name);
            let count = if needle.is_empty() {
                data.len() as i64 + 1
            } else if needle.len() > data.len() {
                0
            } else {
                let mut count = 0i64;
                let mut i = 0usize;
                while i + needle.len() <= data.len() {
                    if &data[i..i + needle.len()] == needle {
                        count += 1;
                        i += needle.len();
                    } else {
                        i += 1;
                    }
                }
                count
            };
            Ok(Value::Int(count))
        }
        // ST-1517 (0.28-1/VD-1080/ADR-059): cắt lặp mẫu dãy byte; pattern rỗng ⇒ nguyên data; trim_matches bỏ đầu trước rồi cuối phần còn lại, không cắt chồng; tuyến tính.
        StdId::BytesTrimMatches | StdId::BytesTrimStartMatches | StdId::BytesTrimEndMatches => {
            let data = bytes_arg(args, 0, name);
            let pattern = bytes_arg(args, 1, name);
            if pattern.is_empty() {
                return Ok(Value::Bytes(data.to_vec()));
            }
            let mut start = 0usize;
            let mut end = data.len();
            if matches!(id, StdId::BytesTrimMatches | StdId::BytesTrimStartMatches) {
                while end - start >= pattern.len() && &data[start..start + pattern.len()] == pattern
                {
                    start += pattern.len();
                }
            }
            if matches!(id, StdId::BytesTrimMatches | StdId::BytesTrimEndMatches) {
                while end - start >= pattern.len() && &data[end - pattern.len()..end] == pattern {
                    end -= pattern.len();
                }
            }
            Ok(Value::Bytes(data[start..end].to_vec()))
        }
        // ST-1520 (0.29-1/VD-1082/ADR-060): bỏ khoảng trắng ASCII như `u8::is_ascii_whitespace` (space, \t, \n, 0x0C, \r; không gồm 0x0B/0x00/0x85/0xA0/≥0x80).
        StdId::BytesTrimAscii | StdId::BytesTrimAsciiStart | StdId::BytesTrimAsciiEnd => {
            let data = bytes_arg(args, 0, name);
            let ws = |b: u8| matches!(b, b' ' | b'\t' | b'\n' | 0x0C | b'\r');
            let mut start = 0usize;
            let mut end = data.len();
            if matches!(id, StdId::BytesTrimAscii | StdId::BytesTrimAsciiStart) {
                while start < data.len() && ws(data[start]) {
                    start += 1;
                }
            }
            if matches!(id, StdId::BytesTrimAscii | StdId::BytesTrimAsciiEnd) {
                while end > start && ws(data[end - 1]) {
                    end -= 1;
                }
            }
            Ok(Value::Bytes(data[start..end].to_vec()))
        }
        // ST-1523 (0.30-1/VD-1084/ADR-061): `splitn` tối đa `n` phần, phần cuối giữ nguyên; `n < 0` trap `VS0501`, `n == 0` ⇒ `[]`, `n == 1` ⇒ `[data]`; `sep` rỗng theo bảng Rust `str::splitn`.
        StdId::BytesSplitn => {
            let data = bytes_arg(args, 0, name);
            let sep = bytes_arg(args, 1, name);
            let Value::Int(n) = &args[2] else {
                unreachable!("`{name}`: đối số 3 đã được kiểm là int")
            };
            let n = *n;
            if n < 0 {
                return Err(loi(
                    format!("`{name}`: số phần `n` phải ≥ 0, được {n}"),
                    span,
                ));
            }
            if n == 0 {
                return Ok(Value::list(Vec::new()));
            }
            if n == 1 {
                return Ok(Value::list(vec![Value::Bytes(data.to_vec())]));
            }
            let n = usize::try_from(n).unwrap_or(usize::MAX);
            let max_parts = if sep.is_empty() {
                n.min(data.len().saturating_add(2))
            } else {
                n.min(data.len().saturating_add(1))
            };
            if max_parts > MAX_LIST_ELEMS {
                return Err(loi(
                    format!("`{name}`: kết quả quá lớn ({max_parts} phần tử > 10^7)"),
                    span,
                ));
            }
            let mut out: Vec<Value> = Vec::with_capacity(max_parts);
            if sep.is_empty() {
                let splits = (n - 1).min(data.len().saturating_add(1));
                for k in 0..splits {
                    let part = if k == 0 {
                        Vec::new()
                    } else {
                        data[k - 1..k].to_vec()
                    };
                    out.push(Value::Bytes(part));
                }
                out.push(Value::Bytes(data[(splits - 1).min(data.len())..].to_vec()));
                return Ok(Value::list(out));
            }
            let mut start = 0usize;
            let mut i = 0usize;
            let mut splits = 0usize;
            while splits + 1 < n && i + sep.len() <= data.len() {
                if &data[i..i + sep.len()] == sep {
                    out.push(Value::Bytes(data[start..i].to_vec()));
                    splits += 1;
                    i += sep.len();
                    start = i;
                } else {
                    i += 1;
                }
            }
            out.push(Value::Bytes(data[start..].to_vec()));
            Ok(Value::list(out))
        }
        // ST-1547/1550 (0.38-0.39/VD-1100/1102/ADR-069/070): vị từ ASCII trên bytes.
        StdId::BytesIsAscii
        | StdId::BytesIsAsciiDigit
        | StdId::BytesIsAsciiAlphabetic
        | StdId::BytesIsAsciiAlphanumeric
        | StdId::BytesIsAsciiWhitespace
        | StdId::BytesIsAsciiHexdigit
        | StdId::BytesIsAsciiLowercase
        | StdId::BytesIsAsciiUppercase
        | StdId::BytesIsAsciiControl
        | StdId::BytesIsAsciiGraphic
        | StdId::BytesIsAsciiPunctuation => ascii_pred::goi(id, bytes_arg(args, 0, name)),
        // ST-1553 (0.40-1/VD-1104/ADR-071): `bytes.is_empty`/`repeat`/`reverse`.
        StdId::BytesIsEmpty | StdId::BytesRepeat | StdId::BytesReverse => {
            ops::goi(name, id, args, span)
        }
        // ST-1556 (0.41-1/VD-1106/ADR-072): `bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix`.
        StdId::BytesRemovePrefix
        | StdId::BytesRemoveSuffix
        | StdId::BytesStripPrefix
        | StdId::BytesStripSuffix => {
            affix::goi(id, bytes_arg(args, 0, name), bytes_arg(args, 1, name))
        }
        // ST-1559 (0.42-1/VD-1108/ADR-073): `bytes.chunks`/`bytes.windows` (slice::chunks/windows).
        StdId::BytesChunks | StdId::BytesWindows => chunk_win::goi(name, id, args, span),
        // ST-1544 (0.37-1/VD-1098/ADR-068): `bytes.split_terminator` — bỏ phần rỗng cuối khi `data` kết thúc bằng `sep` (Rust `str::split_terminator` trên byte); trần `MAX_LIST_ELEMS`.
        StdId::BytesSplitTerminator => {
            let (d, p) = (bytes_arg(args, 0, name), bytes_arg(args, 1, name));
            split_terminator::goi(name, d, p, span)
        }
        // ST-1541 (0.36-1/VD-1096/ADR-067): `bytes.split_inclusive` — giữ `sep` cuối mỗi phần (trừ phần cuối); `sep` rỗng theo bảng Rust `str::split_inclusive`; trần `MAX_LIST_ELEMS`.
        StdId::BytesSplitInclusive => {
            let data = bytes_arg(args, 0, name);
            let sep = bytes_arg(args, 1, name);
            split_inclusive::goi(name, data, sep, span)
        }
        // ST-1538 (0.35-1/VD-1094/ADR-066): `bytes.rsplitn` — tách phải→trái tối đa `n` phần, trả theo thứ tự phải→trái (Rust `str::rsplitn` trên byte); `n < 0` trap `VS0501`; `n == 0` ⇒ `[]`; `n == 1` ⇒ `[data]`; `sep` rỗng theo bảng Rust `str::rsplitn`.
        StdId::BytesRsplitn => {
            let data = bytes_arg(args, 0, name);
            let sep = bytes_arg(args, 1, name);
            let Value::Int(n) = &args[2] else {
                unreachable!("`{name}`: đối số 3 đã được kiểm là int")
            };
            let n = *n;
            if n < 0 {
                return Err(loi(
                    format!("`{name}`: số phần `n` phải ≥ 0, được {n}"),
                    span,
                ));
            }
            if n == 0 {
                return Ok(Value::list(Vec::new()));
            }
            if n == 1 {
                return Ok(Value::list(vec![Value::Bytes(data.to_vec())]));
            }
            let n = usize::try_from(n).unwrap_or(usize::MAX);
            let max_parts = if sep.is_empty() {
                n.min(data.len().saturating_add(2))
            } else {
                n.min(data.len().saturating_add(1))
            };
            if max_parts > MAX_LIST_ELEMS {
                return Err(loi(
                    format!("`{name}`: kết quả quá lớn ({max_parts} phần tử > 10^7)"),
                    span,
                ));
            }
            let mut out: Vec<Value> = Vec::with_capacity(max_parts);
            if sep.is_empty() {
                let splits = (n - 1).min(data.len().saturating_add(1));
                let len = data.len();
                for k in 0..splits {
                    let part = if k == 0 {
                        Vec::new()
                    } else {
                        data[len - k..len - k + 1].to_vec()
                    };
                    out.push(Value::Bytes(part));
                }
                let rest_end = (len + 1).saturating_sub(splits);
                out.push(Value::Bytes(data[..rest_end].to_vec()));
                return Ok(Value::list(out));
            }
            let mut end = data.len();
            let mut i = data.len();
            let mut splits = 0usize;
            while splits + 1 < n && i >= sep.len() {
                if &data[i - sep.len()..i] == sep {
                    out.push(Value::Bytes(data[i..end].to_vec()));
                    splits += 1;
                    end = i - sep.len();
                    i = end;
                } else {
                    i -= 1;
                }
            }
            out.push(Value::Bytes(data[..end].to_vec()));
            Ok(Value::list(out))
        }
        // ST-1523 (0.30-1/VD-1084/ADR-061): `bytes.replace_n` — thay tối đa `n` lần khớp không chồng đầu tiên trái→phải; `n < 0` trap `VS0501`; `n == 0` ⇒ bản sao; `old` rỗng theo bảng Rust `replacen` trên đơn vị byte; trần `MAX_BYTES` như `bytes.replace`.
        StdId::BytesReplaceN => {
            let data = bytes_arg(args, 0, name);
            let old = bytes_arg(args, 1, name);
            let new = bytes_arg(args, 2, name);
            let Value::Int(n) = &args[3] else {
                unreachable!("`{name}`: đối số 4 đã được kiểm là int")
            };
            let n = *n;
            if n < 0 {
                return Err(loi(
                    format!("`{name}`: số lần `n` phải ≥ 0, được {n}"),
                    span,
                ));
            }
            if n == 0 {
                return Ok(Value::Bytes(data.to_vec()));
            }
            let n = usize::try_from(n).unwrap_or(usize::MAX);
            let too_big = |tong: usize| {
                Err(loi(
                    format!("`{name}`: kết quả quá lớn ({tong} byte > 10^7)"),
                    span,
                ))
            };
            if old.is_empty() {
                let ins = n.min(data.len().saturating_add(1));
                let tong = data.len().saturating_add(ins.saturating_mul(new.len()));
                if tong > MAX_BYTES {
                    return too_big(tong);
                }
                let mut out = Vec::with_capacity(tong);
                let mut inserted = 0usize;
                for i in 0..=data.len() {
                    if inserted < ins {
                        out.extend_from_slice(new);
                        inserted += 1;
                    }
                    if i < data.len() {
                        out.push(data[i]);
                    }
                }
                return Ok(Value::Bytes(out));
            }
            let mut lan = 0usize;
            let mut i = 0usize;
            while i + old.len() <= data.len() && lan < n {
                if &data[i..i + old.len()] == old {
                    lan += 1;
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
            let mut done = 0usize;
            while i + old.len() <= data.len() && done < lan {
                if &data[i..i + old.len()] == old {
                    out.extend_from_slice(&data[start..i]);
                    out.extend_from_slice(new);
                    i += old.len();
                    start = i;
                    done += 1;
                } else {
                    i += 1;
                }
            }
            out.extend_from_slice(&data[start..]);
            Ok(Value::Bytes(out))
        }
        // ST-1526 (0.31-1/VD-1086/ADR-062): so khớp không phân biệt hoa-thường ASCII (cùng độ dài; A-Z/a-z; byte khác phải giống hệt kể cả 0x00/0x80..=0xFF).
        StdId::BytesEqIgnoreAsciiCase => {
            let a = bytes_arg(args, 0, name);
            let b = bytes_arg(args, 1, name);
            let eq = a.len() == b.len()
                && a.iter()
                    .zip(b.iter())
                    .all(|(x, y)| x.eq_ignore_ascii_case(y));
            Ok(Value::Bool(eq))
        }
        // ST-1526: A-Z → a-z, giữ nguyên mọi byte khác; cùng độ dài, tuyến tính.
        StdId::BytesToAsciiLowercase => {
            let data = bytes_arg(args, 0, name);
            let mut out = data.to_vec();
            out.make_ascii_lowercase();
            Ok(Value::Bytes(out))
        }
        // ST-1526: a-z → A-Z, giữ nguyên mọi byte khác; cùng độ dài, tuyến tính.
        StdId::BytesToAsciiUppercase => {
            let data = bytes_arg(args, 0, name);
            let mut out = data.to_vec();
            out.make_ascii_uppercase();
            Ok(Value::Bytes(out))
        }
        // ST-1529 (0.32-1/VD-1088/ADR-063): tiền tố không phân biệt hoa-thường ASCII; prefix rỗng ⇒ true.
        StdId::BytesStartsWithIgnoreAsciiCase => {
            let data = bytes_arg(args, 0, name);
            let prefix = bytes_arg(args, 1, name);
            let ok =
                data.len() >= prefix.len() && data[..prefix.len()].eq_ignore_ascii_case(prefix);
            Ok(Value::Bool(ok))
        }
        // ST-1529: hậu tố không phân biệt hoa-thường ASCII; suffix rỗng ⇒ true.
        StdId::BytesEndsWithIgnoreAsciiCase => {
            let data = bytes_arg(args, 0, name);
            let suffix = bytes_arg(args, 1, name);
            let ok = data.len() >= suffix.len()
                && data[data.len() - suffix.len()..].eq_ignore_ascii_case(suffix);
            Ok(Value::Bool(ok))
        }
        // ST-1532 (0.33-1/VD-1090/ADR-064): tìm lần khớp đầu tiên không phân biệt hoa-thường ASCII; needle rỗng ⇒ Some(0); không khớp/dài hơn ⇒ None; không cấp phát.
        StdId::BytesFindIgnoreAsciiCase => {
            let data = bytes_arg(args, 0, name);
            let needle = bytes_arg(args, 1, name);
            let pos = if needle.is_empty() {
                Some(0)
            } else if needle.len() > data.len() {
                None
            } else {
                data.windows(needle.len())
                    .position(|w| w.eq_ignore_ascii_case(needle))
            };
            Ok(Value::opt(pos.map(|i| Value::Int(i as i64))))
        }
        // ST-1532: kiểm dãy con không phân biệt hoa-thường ASCII; needle rỗng ⇒ true; không cấp phát.
        StdId::BytesContainsIgnoreAsciiCase => {
            let data = bytes_arg(args, 0, name);
            let needle = bytes_arg(args, 1, name);
            let ok = needle.is_empty()
                || (needle.len() <= data.len()
                    && data
                        .windows(needle.len())
                        .any(|w| w.eq_ignore_ascii_case(needle)));
            Ok(Value::Bool(ok))
        }
        // ST-1535 (0.34-1/VD-1092/ADR-065): đếm lần khớp không chồng trái→phải theo eq_ignore_ascii_case; needle rỗng ⇒ len(data)+1 (b"" ⇒ 1); không cấp phát.
        StdId::BytesCountIgnoreAsciiCase => {
            let data = bytes_arg(args, 0, name);
            let needle = bytes_arg(args, 1, name);
            let count = if needle.is_empty() {
                data.len().saturating_add(1)
            } else if needle.len() > data.len() {
                0
            } else {
                let mut count = 0usize;
                let mut i = 0usize;
                while i + needle.len() <= data.len() {
                    if data[i..i + needle.len()].eq_ignore_ascii_case(needle) {
                        count += 1;
                        i += needle.len();
                    } else {
                        i += 1;
                    }
                }
                count
            };
            Ok(Value::Int(count as i64))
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
                    // **ST-1137**: Value::Int âm không được bọc thành u64 khổng lồ; đồng bộ với u16/u32 ở trên (trả Err dữ liệu ngoài miền).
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
mod affix;
mod ascii_pred;
mod chunk_win;
mod ops;
mod split_inclusive;
mod split_terminator;
#[cfg(test)]
mod tests;
