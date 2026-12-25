// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 117 (VD-514)** — `std.base64` thuần Rust, 0 dep.
//!
//! `encode`/`decode` dùng bảng chuẩn (có padding); `encode_url`/`decode_url` dùng bảng
//! URL-safe (`-_`, không padding). `decode*` trả `Result`, không trap dữ liệu sai; `encode`
//! trap `VS0501` nếu phần tử `list[int]` ngoài `0..=255`.

use super::super::*;

const STD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// **ST-1490 (0.19-2/VD-1062)**: ghi trực tiếp `Vec<u8>` (ASCII) rồi `from_utf8` một lần thay
/// `String::push` từng ký tự; xử lý khối 3 byte chính + phần dư 1/2 byte, giữ nguyên byte đầu ra.
fn enc(bytes: &[u8], alphabet: &[u8; 64], pad: bool) -> String {
    let mut out = Vec::with_capacity(bytes.len().div_ceil(3) * 4);
    let (chunks, rem) = bytes.as_chunks::<3>();
    for chunk in chunks {
        let n = ((chunk[0] as u32) << 16) | ((chunk[1] as u32) << 8) | (chunk[2] as u32);
        out.push(alphabet[(n >> 18) as usize & 63]);
        out.push(alphabet[(n >> 12) as usize & 63]);
        out.push(alphabet[(n >> 6) as usize & 63]);
        out.push(alphabet[n as usize & 63]);
    }
    if rem.len() == 1 {
        let n = (rem[0] as u32) << 16;
        out.push(alphabet[(n >> 18) as usize & 63]);
        out.push(alphabet[(n >> 12) as usize & 63]);
        if pad {
            out.push(b'=');
            out.push(b'=');
        }
    } else if rem.len() == 2 {
        let n = ((rem[0] as u32) << 16) | ((rem[1] as u32) << 8);
        out.push(alphabet[(n >> 18) as usize & 63]);
        out.push(alphabet[(n >> 12) as usize & 63]);
        out.push(alphabet[(n >> 6) as usize & 63]);
        if pad {
            out.push(b'=');
        }
    }
    String::from_utf8(out).expect("base64 ASCII luôn là UTF-8 hợp lệ")
}

/// Bảng tra 256 byte: `0..=63` = giá trị 6 bit, `0xFF` = ký tự không thuộc bảng.
/// Dựng const từ bảng chữ cái 64 ký tự nên hai bảng chuẩn/URL-safe luôn khớp nhau.
const fn bang_giai(alphabet: &[u8; 64]) -> [u8; 256] {
    let mut t = [0xFFu8; 256];
    let mut i = 0usize;
    while i < 64 {
        t[alphabet[i] as usize] = i as u8;
        i += 1;
    }
    t
}

const BANG_STD: [u8; 256] = bang_giai(STD);
const BANG_URL: [u8; 256] = bang_giai(URL);

/// Giải mã base64 chuẩn cho tầng hạ tầng (`http.serve` nhận thân nhị phân).
pub(crate) fn giai_ma_chuan(s: &str) -> Result<Vec<u8>, String> {
    dec(s, &BANG_STD)
}

/// **ST-1486 (0.18-2/VD-1060)**: tra bảng 256 byte thay quét tuyến tính 64 ký tự mỗi byte;
/// giữ nguyên quy tắc padding/bit đệm/lỗi và thông điệp lỗi từng byte.
fn dec(s: &str, bang: &[u8; 256]) -> Result<Vec<u8>, String> {
    let raw = s.as_bytes();
    let mut end = raw.len();
    let mut pad = 0;
    while end > 0 && raw[end - 1] == b'=' {
        end -= 1;
        pad += 1;
    }
    if pad > 2 {
        return Err("base64: quá 2 dấu `=`".to_string());
    }
    if pad > 0 && !raw.len().is_multiple_of(4) {
        return Err("base64: chuỗi có padding phải dài bội 4".to_string());
    }
    let data = &raw[..end];
    if data.len() % 4 == 1 {
        return Err("base64: độ dài dữ liệu không hợp lệ".to_string());
    }
    let mut out = Vec::with_capacity(data.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u32;
    for &c in data {
        let v = bang[c as usize];
        if v == 0xFF {
            return Err(format!("base64: ký tự không hợp lệ `{}`", c as char));
        }
        buf = (buf << 6) | (v as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    if bits > 0 && buf != 0 {
        return Err("base64: bit đệm khác 0".to_string());
    }
    Ok(out)
}

/// **Sóng 185 (VD-582)**: lỗi phần tử (không phải int / ngoài 0..=255) thành `Err` dữ liệu
/// của `Result[str, Error]` — đối xứng với `crypto.hex_encode`; cấp `.vis` vẫn trap ở tầng
/// kiểm kiểu (`helper.rs`).
fn danh_sach_bytes(args: &[Value], name: &str) -> Result<Vec<u8>, String> {
    let Value::List(xs) = &args[0] else {
        unreachable!("kiem_by_id đã kiểm list[int]")
    };
    let mut out = Vec::with_capacity(xs.len());
    for (i, v) in xs.iter().enumerate() {
        let Value::Int(n) = v else {
            return Err(format!("`{name}`: phần tử {i} phải là int 0..=255"));
        };
        let b =
            u8::try_from(*n).map_err(|_| format!("`{name}`: phần tử {i} = {n} ngoài 0..=255"))?;
        out.push(b);
    }
    Ok(out)
}

fn bytes_value(out: Vec<u8>) -> Value {
    Value::list(out.into_iter().map(|b| Value::Int(b as i64)).collect())
}

pub(crate) fn goi(id: StdId, args: &[Value], _span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::Base64Encode => match danh_sach_bytes(args, "base64.encode") {
            Ok(b) => Ok(Value::ok(Value::Str(enc(&b, STD, true)))),
            Err(m) => Ok(err_std(name, m)),
        },
        StdId::Base64EncodeUrl => match danh_sach_bytes(args, "base64.encode_url") {
            Ok(b) => Ok(Value::ok(Value::Str(enc(&b, URL, false)))),
            Err(m) => Ok(err_std(name, m)),
        },
        StdId::Base64Decode => {
            let Value::Str(s) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm str")
            };
            match dec(s, &BANG_STD) {
                Ok(b) => Ok(Value::ok(bytes_value(b))),
                Err(m) => Ok(err_std(name, m)),
            }
        }
        StdId::Base64DecodeUrl => {
            let Value::Str(s) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm str")
            };
            match dec(s, &BANG_URL) {
                Ok(b) => Ok(Value::ok(bytes_value(b))),
                Err(m) => Ok(err_std(name, m)),
            }
        }
        StdId::Base64EncodeStr => {
            let Value::Str(s) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm str")
            };
            Ok(Value::Str(enc(s.as_bytes(), STD, true)))
        }
        StdId::Base64DecodeStr => {
            let Value::Str(s) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm str")
            };
            match dec(s, &BANG_STD).and_then(|b| {
                String::from_utf8(b)
                    .map_err(|_| "base64: byte giải mã không phải UTF-8".to_string())
            }) {
                Ok(s) => Ok(Value::ok(Value::Str(s))),
                Err(m) => Ok(err_std(name, m)),
            }
        }
        StdId::Base64EncodeBytes => {
            let Value::Bytes(b) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm bytes")
            };
            Ok(Value::Str(enc(b, STD, true)))
        }
        StdId::Base64DecodeBytes => {
            let Value::Str(s) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm str")
            };
            match dec(s, &BANG_STD) {
                Ok(b) => Ok(Value::ok(Value::Bytes(b))),
                Err(m) => Ok(err_std(name, m)),
            }
        }
        // **ST-1489 (0.19-1/VD-1062/ADR-050)**: URL-safe không padding cho `bytes`.
        StdId::Base64EncodeUrlBytes => {
            let Value::Bytes(b) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm bytes")
            };
            Ok(Value::Str(enc(b, URL, false)))
        }
        StdId::Base64DecodeUrlBytes => {
            let Value::Str(s) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm str")
            };
            match dec(s, &BANG_URL) {
                Ok(b) => Ok(Value::ok(Value::Bytes(b))),
                Err(m) => Ok(err_std(name, m)),
            }
        }
        // **ST-1499 (0.22-1/VD-1068/ADR-053)**: URL-safe không padding cho `str`.
        StdId::Base64EncodeUrlStr => {
            let Value::Str(s) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm str")
            };
            Ok(Value::Str(enc(s.as_bytes(), URL, false)))
        }
        StdId::Base64DecodeUrlStr => {
            let Value::Str(s) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm str")
            };
            match dec(s, &BANG_URL).and_then(|b| {
                String::from_utf8(b)
                    .map_err(|_| "base64: byte giải mã không phải UTF-8".to_string())
            }) {
                Ok(s) => Ok(Value::ok(Value::Str(s))),
                Err(m) => Ok(err_std(name, m)),
            }
        }
        _ => unreachable!("dispatch::base64::goi chỉ nhận StdId::Base64*"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enc_str(s: &str) -> String {
        match goi(
            StdId::Base64EncodeStr,
            &[Value::Str(s.into())],
            Span::new(0, 0),
        )
        .unwrap()
        {
            Value::Str(x) => x,
            _ => panic!(),
        }
    }

    #[test]
    fn vector_chuan_va_roundtrip() {
        assert_eq!(enc_str(""), "");
        assert_eq!(enc_str("f"), "Zg==");
        assert_eq!(enc_str("fo"), "Zm8=");
        assert_eq!(enc_str("foo"), "Zm9v");
        assert_eq!(enc_str("foob"), "Zm9vYg==");
        assert_eq!(enc_str("fooba"), "Zm9vYmE=");
        assert_eq!(enc_str("foobar"), "Zm9vYmFy");
        for s in ["", "f", "fo", "foo", "xin chào 😀", "ăâđêôơư"] {
            let b = match goi(
                StdId::Base64EncodeStr,
                &[Value::Str(s.into())],
                Span::new(0, 0),
            )
            .unwrap()
            {
                Value::Str(x) => x,
                _ => panic!(),
            };
            let out = goi(StdId::Base64DecodeStr, &[Value::Str(b)], Span::new(0, 0)).unwrap();
            assert!(
                matches!(&out, Value::Enum(e) if e.variant == "Ok" && matches!(&e.args[0], Value::Str(x) if x == s)),
                "roundtrip sai cho {s:?}"
            );
        }
    }

    #[test]
    fn url_safe_khong_padding() {
        let b = match goi(
            StdId::Base64EncodeUrl,
            &[Value::list(vec![Value::Int(251), Value::Int(255)])],
            Span::new(0, 0),
        )
        .unwrap()
        {
            Value::Enum(e) if e.variant == "Ok" => match &e.args[0] {
                Value::Str(x) => x.clone(),
                other => panic!("Ok phải chứa str: {other:?}"),
            },
            other => panic!("encode_url phải Ok: {other:?}"),
        };
        assert_eq!(b, "-_8");
        let out = goi(StdId::Base64DecodeUrl, &[Value::Str(b)], Span::new(0, 0)).unwrap();
        assert!(matches!(&out, Value::Enum(e) if e.variant == "Ok"));
    }

    #[test]
    fn st975_base64_bytes_roundtrip() {
        let goc: Vec<u8> = (0u8..=255).collect();
        let enc = goi(
            StdId::Base64EncodeBytes,
            &[Value::Bytes(goc.clone())],
            Span::new(0, 0),
        )
        .unwrap();
        let Value::Str(s) = enc else {
            panic!("encode_bytes phải trả str")
        };
        let out = goi(StdId::Base64DecodeBytes, &[Value::Str(s)], Span::new(0, 0)).unwrap();
        let Value::Enum(e) = &out else {
            panic!("decode_bytes phải trả Result")
        };
        assert_eq!(e.variant, "Ok");
        match e.args.get(0) {
            Some(Value::Bytes(b)) => assert_eq!(b, &goc),
            other => panic!("Ok phải chứa bytes, được {other:?}"),
        }
        let bad = goi(
            StdId::Base64DecodeBytes,
            &[Value::Str("!!".into())],
            Span::new(0, 0),
        )
        .unwrap();
        assert!(matches!(&bad, Value::Enum(e) if e.variant == "Err"));
    }

    #[test]
    fn decode_sai_tra_err_khong_trap() {
        for s in ["a", "====", "Zm9v$", "Zg==="] {
            let out = goi(
                StdId::Base64Decode,
                &[Value::Str(s.into())],
                Span::new(0, 0),
            )
            .unwrap();
            assert!(
                matches!(&out, Value::Enum(e) if e.variant == "Err"),
                "phải Err cho {s:?}"
            );
        }
    }

    #[test]
    fn st1486_bang_tra_256_va_loi_giu_nguyen() {
        // Bảng tra chỉ nhận đúng 64 ký tự alphabet; mọi byte khác (kể cả >= 128) là 0xFF.
        for (bang, alphabet) in [(&BANG_STD, STD), (&BANG_URL, URL)] {
            for b in 0u8..=255 {
                let hop_le = alphabet.contains(&b);
                assert_eq!(bang[b as usize] != 0xFF, hop_le, "byte {b}");
                if hop_le {
                    assert_eq!(alphabet[bang[b as usize] as usize], b);
                }
            }
        }
        assert_eq!(dec("Zg==", &BANG_STD).unwrap(), b"f");
        assert_eq!(dec("Zm8=", &BANG_STD).unwrap(), b"fo");
        assert_eq!(dec("Zm9v", &BANG_STD).unwrap(), b"foo");
        assert_eq!(dec("-_8", &BANG_URL).unwrap(), vec![251, 255]);
        assert_eq!(
            dec("a", &BANG_STD).unwrap_err(),
            "base64: độ dài dữ liệu không hợp lệ"
        );
        assert_eq!(
            dec("Zg===", &BANG_STD).unwrap_err(),
            "base64: quá 2 dấu `=`"
        );
        assert_eq!(
            dec("Zg=", &BANG_STD).unwrap_err(),
            "base64: chuỗi có padding phải dài bội 4"
        );
        assert_eq!(
            dec("Zm9$", &BANG_STD).unwrap_err(),
            "base64: ký tự không hợp lệ `$`"
        );
        assert_eq!(
            dec("Zm9-", &BANG_STD).unwrap_err(),
            "base64: ký tự không hợp lệ `-`"
        );
        assert_eq!(
            dec("Zm9v-", &BANG_STD).unwrap_err(),
            "base64: độ dài dữ liệu không hợp lệ"
        );
        assert_eq!(
            dec("Zh==", &BANG_STD).unwrap_err(),
            "base64: bit đệm khác 0"
        );
        // Byte >= 128 không thuộc alphabet, thông điệp vẫn theo `c as char` như cũ.
        assert_eq!(
            dec("é", &BANG_STD).unwrap_err(),
            "base64: ký tự không hợp lệ `Ã`"
        );
    }

    #[test]
    fn st1486_roundtrip_moi_do_dai_va_pseudo_random() {
        let mut x = 0x1234_5678_9abc_def0u64;
        for len in 0..=96usize {
            let mut goc = Vec::with_capacity(len);
            for _ in 0..len {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                goc.push((x & 0xFF) as u8);
            }
            let s = enc(&goc, STD, true);
            assert_eq!(dec(&s, &BANG_STD).unwrap(), goc, "len={len}");
            let u = enc(&goc, URL, false);
            assert_eq!(dec(&u, &BANG_URL).unwrap(), goc, "url len={len}");
        }
    }

    #[test]
    fn st1489_url_bytes_khop_bien_the_list_va_loi() {
        let goc: Vec<u8> = (0u8..=255).collect();
        let enc_b = match goi(
            StdId::Base64EncodeUrlBytes,
            &[Value::Bytes(goc.clone())],
            Span::new(0, 0),
        )
        .unwrap()
        {
            Value::Str(s) => s,
            other => panic!("encode_url_bytes phải trả str: {other:?}"),
        };
        let enc_l = match goi(
            StdId::Base64EncodeUrl,
            &[Value::list(
                goc.iter().map(|&b| Value::Int(b as i64)).collect(),
            )],
            Span::new(0, 0),
        )
        .unwrap()
        {
            Value::Enum(e) if e.variant == "Ok" => match &e.args[0] {
                Value::Str(s) => s.clone(),
                other => panic!("encode_url Ok phải chứa str: {other:?}"),
            },
            other => panic!("encode_url phải Ok: {other:?}"),
        };
        assert_eq!(enc_b, enc_l, "encode_url_bytes ≡ encode_url");
        assert!(!enc_b.contains('='), "URL-safe không padding");
        assert_eq!(
            enc_b.len(),
            goc.len().div_ceil(3) * 4 - (3 - (goc.len() % 3)) % 3
        );
        // decode_url_bytes ≡ decode_url trên cùng chuỗi.
        let dec_b = match goi(
            StdId::Base64DecodeUrlBytes,
            &[Value::Str(enc_b.clone())],
            Span::new(0, 0),
        )
        .unwrap()
        {
            Value::Enum(e) if e.variant == "Ok" => match &e.args[0] {
                Value::Bytes(b) => b.clone(),
                other => panic!("decode_url_bytes Ok phải chứa bytes: {other:?}"),
            },
            other => panic!("decode_url_bytes phải Ok: {other:?}"),
        };
        assert_eq!(dec_b, goc);
        let dec_l = goi(
            StdId::Base64DecodeUrl,
            &[Value::Str(enc_b.clone())],
            Span::new(0, 0),
        )
        .unwrap();
        assert!(matches!(&dec_l, Value::Enum(e) if e.variant == "Ok"));
        for (s, mong) in [
            ("!!", "base64: ký tự không hợp lệ `!`"),
            ("A", "base64: độ dài dữ liệu không hợp lệ"),
            ("Zg===", "base64: quá 2 dấu `=`"),
            ("Zh", "base64: bit đệm khác 0"),
        ] {
            let out = goi(
                StdId::Base64DecodeUrlBytes,
                &[Value::Str(s.into())],
                Span::new(0, 0),
            )
            .unwrap();
            match out {
                Value::Enum(e) if e.variant == "Err" => match &e.args[0] {
                    Value::Record(rec) => {
                        let msg = rec
                            .fields
                            .iter()
                            .find_map(|(k, v)| {
                                if k == "message" {
                                    match v {
                                        Value::Str(m) => Some(m.clone()),
                                        _ => None,
                                    }
                                } else {
                                    None
                                }
                            })
                            .unwrap_or_default();
                        assert_eq!(msg, mong, "lỗi decode_url_bytes {s:?}");
                    }
                    other => panic!("Err phải là Error record: {other:?}"),
                },
                other => panic!("phải Err cho {s:?}: {other:?}"),
            }
        }
        assert_eq!(
            match goi(
                StdId::Base64EncodeUrlBytes,
                &[Value::Bytes(vec![])],
                Span::new(0, 0)
            )
            .unwrap()
            {
                Value::Str(s) => s,
                other => panic!("phải str: {other:?}"),
            },
            ""
        );
    }

    #[test]
    fn st1490_enc_khop_tham_chieu_va_moi_bien() {
        fn tham_chieu(bytes: &[u8], alphabet: &[u8; 64], pad: bool) -> String {
            let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
            for chunk in bytes.chunks(3) {
                let b0 = chunk[0] as u32;
                let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
                let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
                let n = (b0 << 16) | (b1 << 8) | b2;
                out.push(alphabet[(n >> 18) as usize & 63] as char);
                out.push(alphabet[(n >> 12) as usize & 63] as char);
                if chunk.len() > 1 {
                    out.push(alphabet[(n >> 6) as usize & 63] as char);
                } else if pad {
                    out.push('=');
                }
                if chunk.len() > 2 {
                    out.push(alphabet[n as usize & 63] as char);
                } else if pad {
                    out.push('=');
                }
            }
            out
        }
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        for len in 0..=64usize {
            let mut raw = Vec::with_capacity(len);
            for _ in 0..len {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                raw.push((x & 0xFF) as u8);
            }
            assert_eq!(
                enc(&raw, STD, true),
                tham_chieu(&raw, STD, true),
                "std len={len}"
            );
            assert_eq!(
                enc(&raw, URL, false),
                tham_chieu(&raw, URL, false),
                "url len={len}"
            );
        }
        // Các độ dài dư 1/2 byte với padding và không padding.
        for s in [
            "",
            "f",
            "fo",
            "foo",
            "foob",
            "fooba",
            "foobar",
            "xin chào 😀",
        ] {
            assert_eq!(
                enc(s.as_bytes(), STD, true),
                tham_chieu(s.as_bytes(), STD, true)
            );
            assert_eq!(
                dec(&enc(s.as_bytes(), STD, true), &BANG_STD).unwrap(),
                s.as_bytes()
            );
            assert_eq!(
                dec(&enc(s.as_bytes(), URL, false), &BANG_URL).unwrap(),
                s.as_bytes()
            );
        }
    }

    #[test]
    fn st1499_url_str_roundtrip_khop_bytes_va_loi() {
        let enc = |s: &str| match goi(
            StdId::Base64EncodeUrlStr,
            &[Value::Str(s.into())],
            Span::new(0, 0),
        )
        .unwrap()
        {
            Value::Str(x) => x,
            other => panic!("encode_url_str phải trả str: {other:?}"),
        };
        let dec = |s: &str| {
            goi(
                StdId::Base64DecodeUrlStr,
                &[Value::Str(s.into())],
                Span::new(0, 0),
            )
            .unwrap()
        };
        for s in [
            "",
            "f",
            "fo",
            "foo",
            "xin chào 😀",
            "ăâđêôơư",
            "\u{fb}\u{ff}?",
        ] {
            let u = enc(s);
            assert!(
                !u.contains('+') && !u.contains('/') && !u.contains('='),
                "{s:?} -> {u:?}"
            );
            // Khớp encode_url_bytes(bytes.from_str) / decode_url_bytes.
            let bytes = Value::Bytes(s.as_bytes().to_vec());
            let Value::Str(ub) =
                goi(StdId::Base64EncodeUrlBytes, &[bytes], Span::new(0, 0)).unwrap()
            else {
                panic!()
            };
            assert_eq!(u, ub);
            let out = dec(&u);
            assert!(
                matches!(&out, Value::Enum(e) if e.variant == "Ok" && matches!(&e.args[0], Value::Str(x) if x == s)),
                "{s:?} -> {out:?}"
            );
        }
        // Cùng quy tắc padding/bit đệm với decode_url: "Zg==" -> "f".
        assert!(
            matches!(dec("Zg=="), Value::Enum(e) if e.variant == "Ok" && matches!(&e.args[0], Value::Str(x) if x == "f"))
        );
        // Ký tự invalid / bit đệm khác 0 / UTF-8 invalid đều Err(Error) dữ liệu, không panic.
        for bad in ["!!", "a", "Zh", "-_8=", "_w"] {
            let out = dec(bad);
            assert!(
                matches!(&out, Value::Enum(e) if e.variant == "Err"),
                "{bad:?} phải Err"
            );
        }
        let msg = match dec("_w") {
            Value::Enum(e) if e.variant == "Err" => match &e.args[0] {
                Value::Record(r) => r.fields[0].1.show(),
                _ => panic!(),
            },
            _ => panic!(),
        };
        assert!(msg.contains("UTF-8"), "{msg}");
    }
}
