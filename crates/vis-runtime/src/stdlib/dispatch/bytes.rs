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
                    return Ok(Value::err(Value::ban_ghi_error(
                        format!(
                            "`{name}`: phần tử chỉ số {i} phải là `int`, được `{}`",
                            v.show()
                        ),
                        None,
                    )));
                };
                if !(0..=255).contains(n) {
                    return Ok(Value::err(Value::ban_ghi_error(
                        format!("`{name}`: phần tử chỉ số {i} = {n} ngoài 0..=255"),
                        None,
                    )));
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
                Err((pos, e)) => Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: {e} tại vị trí byte {pos}"),
                    None,
                ))),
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
                Err(e) => Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: dãy byte không phải UTF-8 hợp lệ ({e})"),
                    None,
                ))),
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
            let err = |msg: String| Ok(Value::err(Value::ban_ghi_error(msg, None)));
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
}
