// SPDX-License-Identifier: MIT OR Apache-2.0
use sha2::{Digest, Sha256, Sha512};

use super::super::blake3::{blake3_hex, blake3_keyed_hex};
use super::super::*;

pub(crate) fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    // **ST-420a (VD-503)**: digest 32 byte (SHA-256) ⇒ ghi vào mảng stack `[u8; 64]` rồi
    // `from_utf8` một lần — bỏ 64 lượt `String::push` (mỗi lượt kiểm UTF-8 + tăng len).
    if bytes.len() == 32 {
        let mut buf = [0u8; 64];
        for (i, &b) in bytes.iter().enumerate() {
            buf[2 * i] = HEX[(b >> 4) as usize];
            buf[2 * i + 1] = HEX[(b & 0x0f) as usize];
        }
        return std::str::from_utf8(&buf)
            .expect("hex ASCII luôn là UTF-8 hợp lệ")
            .to_string();
    }
    // **ST-1490 (0.19-2/VD-1062)**: ghi ASCII vào `Vec<u8>` sức chứa chính xác rồi `from_utf8`
    // một lần (thay `String::push` từng ký tự); giữ nguyên đầu ra chữ thường.
    let mut out = Vec::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize]);
        out.push(HEX[(b & 0x0f) as usize]);
    }
    String::from_utf8(out).expect("hex ASCII luôn là UTF-8 hợp lệ")
}

fn err_res(ten: &str, msg: String) -> R<Value> {
    Ok(err_std(ten, msg))
}

/// **ST-873 (VD-896)** — nền có nguồn CSPRNG thật không: Unix `/dev/urandom`, hoặc Windows khi
/// bản build bật feature `windows-csprng` (`ring::rand::SystemRandom`). WASI/khác ⇒ `VS0604`.
fn co_csprng() -> bool {
    cfg!(unix) || cfg!(all(windows, feature = "windows-csprng"))
}

/// **ST-731a (VD-765)** — nguồn CSPRNG của HĐH: `/dev/urandom` trên Unix (0 dep, 0 `unsafe`).
#[cfg(unix)]
fn doc_ngau_nhien(n: usize) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut f = std::fs::File::open("/dev/urandom")?;
    let mut out = vec![0u8; n];
    f.read_exact(&mut out)?;
    Ok(out)
}

/// **ST-873 (VD-896)** — Windows: `ring::rand::SystemRandom` (ring đã có trong workspace, 0 dep
/// mới, 0 `unsafe` trong mã dự án). Feature bật qua `vis-cli` default features.
#[cfg(all(windows, feature = "windows-csprng"))]
fn doc_ngau_nhien(n: usize) -> std::io::Result<Vec<u8>> {
    use ring::rand::SecureRandom;
    let rng = ring::rand::SystemRandom::new();
    let mut out = vec![0u8; n];
    rng.fill(&mut out)
        .map_err(|_| std::io::Error::other("ring::rand::SystemRandom không lấy được entropy"))?;
    Ok(out)
}

#[cfg(not(any(unix, all(windows, feature = "windows-csprng"))))]
fn doc_ngau_nhien(_n: usize) -> std::io::Result<Vec<u8>> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "không có nguồn CSPRNG của HĐH trên nền này",
    ))
}

/// Base64url **không padding** (RFC 4648 §5).
fn base64url(bs: &[u8]) -> String {
    const B: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(bs.len().div_ceil(3) * 4);
    for c in bs.chunks(3) {
        let b0 = c[0] as u32;
        let b1 = *c.get(1).unwrap_or(&0) as u32;
        let b2 = *c.get(2).unwrap_or(&0) as u32;
        out.push(B[(b0 >> 2) as usize] as char);
        out.push(B[(((b0 & 3) << 4) | (b1 >> 4)) as usize] as char);
        if c.len() > 1 {
            out.push(B[(((b1 & 15) << 2) | (b2 >> 6)) as usize] as char);
        }
        if c.len() > 2 {
            out.push(B[(b2 & 63) as usize] as char);
        }
    }
    out
}

fn uuid_v4_tu(bs: &[u8; 16]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut b = *bs;
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let mut out = String::with_capacity(36);
    for (i, x) in b.iter().enumerate() {
        if matches!(i, 4 | 6 | 8 | 10) {
            out.push('-');
        }
        out.push(HEX[(x >> 4) as usize] as char);
        out.push(HEX[(x & 0x0f) as usize] as char);
    }
    out
}

fn bytes_tu_list_result(v: &Value) -> Result<Vec<u8>, String> {
    let xs = match v {
        Value::List(xs) => xs.as_ref(),
        other => return Err(format!("cần list[int], được `{}`", other.show())),
    };
    let mut out = Vec::with_capacity(xs.len());
    for (j, x) in xs.iter().enumerate() {
        match x {
            Value::Int(n) if (0..=255).contains(n) => out.push(*n as u8),
            Value::Int(n) => return Err(format!("phần tử {} ngoài biên byte: {n}", j + 1)),
            other => {
                return Err(format!(
                    "phần tử {} cần int 0..=255, được `{}`",
                    j + 1,
                    other.show()
                ))
            }
        }
    }
    Ok(out)
}

fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut k = if key.len() > 64 {
        Sha256::digest(key).to_vec()
    } else {
        key.to_vec()
    };
    k.resize(64, 0u8);
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }
    let mut inner_hasher = Sha256::new();
    inner_hasher.update(ipad);
    inner_hasher.update(msg);
    let inner = inner_hasher.finalize();
    let mut outer_hasher = Sha256::new();
    outer_hasher.update(opad);
    outer_hasher.update(inner);
    let out = outer_hasher.finalize();
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&out);
    arr
}

fn hmac_sha512(key: &[u8], msg: &[u8]) -> [u8; 64] {
    let mut k = if key.len() > 128 {
        Sha512::digest(key).to_vec()
    } else {
        key.to_vec()
    };
    k.resize(128, 0u8);
    let mut ipad = [0x36u8; 128];
    let mut opad = [0x5cu8; 128];
    for i in 0..128 {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }
    let mut inner = Sha512::new();
    inner.update(ipad);
    inner.update(msg);
    let inner = inner.finalize();
    let mut outer = Sha512::new();
    outer.update(opad);
    outer.update(inner);
    let out = outer.finalize();
    let mut arr = [0u8; 64];
    arr.copy_from_slice(&out);
    arr
}

fn ct_eq_bytes(a: &[u8], b: &[u8]) -> bool {
    let n = a.len().min(b.len());
    let mut diff: u8 = if a.len() == b.len() { 0 } else { 1 };
    for i in 0..n {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

/// **VD-619 (ST-525a)** — parser hex dùng chung cho `crypto.hex_decode` và `bytes.from_hex`.
/// Lỗi trả `(vị trí byte 0-based, lý do)`; độ dài lẻ báo vị trí cuối chuỗi.
/// Bảng tra hex 256 byte: `0..=15` cho `0-9a-fA-F`, `0xFF` cho ký tự khác.
const fn bang_hex() -> [u8; 256] {
    let mut t = [0xFFu8; 256];
    let mut i = 0u8;
    while i < 10 {
        t[(b'0' + i) as usize] = i;
        i += 1;
    }
    let mut i = 0u8;
    while i < 6 {
        t[(b'a' + i) as usize] = 10 + i;
        t[(b'A' + i) as usize] = 10 + i;
        i += 1;
    }
    t
}

const BANG_HEX: [u8; 256] = bang_hex();

/// **ST-1490 (0.19-2/VD-1062)**: tra bảng 256 byte thay `match` từng ký tự; giữ nguyên thứ tự
/// kiểm (độ dài lẻ trước) và vị trí byte 0-based trong lỗi.
pub(crate) fn hex_parse(s: &str) -> Result<Vec<u8>, (usize, String)> {
    let bytes = s.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return Err((bytes.len(), "chuỗi hex có độ dài lẻ".to_string()));
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0usize;
    while i < bytes.len() {
        let hi = BANG_HEX[bytes[i] as usize];
        if hi == 0xFF {
            return Err((i, "ký tự hex không hợp lệ".to_string()));
        }
        let lo = BANG_HEX[bytes[i + 1] as usize];
        if lo == 0xFF {
            return Err((i + 1, "ký tự hex không hợp lệ".to_string()));
        }
        out.push((hi << 4) | lo);
        i += 2;
    }
    Ok(out)
}

fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    hex_parse(s).map_err(|(pos, e)| format!("{e} tại vị trí byte {pos}"))
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::CryptoSha256 => {
            let s = chuoi(name, &args[0], 0, span)?;
            let d = Sha256::digest(s.as_bytes());
            Ok(Value::Str(hex_lower(&d)))
        }
        StdId::CryptoSha256Bytes => match bytes_tu_list_result(&args[0]) {
            Ok(bs) => {
                let d = Sha256::digest(&bs);
                Ok(Value::ok(Value::Str(hex_lower(&d))))
            }
            Err(e) => err_res(name, format!("crypto.sha256_bytes: {e}")),
        },
        StdId::CryptoHmacSha256 => {
            let key = chuoi(name, &args[0], 0, span)?;
            let msg = chuoi(name, &args[1], 1, span)?;
            let mac = hmac_sha256(key.as_bytes(), msg.as_bytes());
            Ok(Value::Str(hex_lower(&mac)))
        }
        StdId::CryptoSha512 => {
            let s = chuoi(name, &args[0], 0, span)?;
            let d = Sha512::digest(s.as_bytes());
            Ok(Value::Str(hex_lower(&d)))
        }
        StdId::CryptoSha512Bytes => match bytes_tu_list_result(&args[0]) {
            Ok(bs) => {
                let d = Sha512::digest(&bs);
                Ok(Value::ok(Value::Str(hex_lower(&d))))
            }
            Err(e) => err_res(name, format!("crypto.sha512_bytes: {e}")),
        },
        StdId::CryptoHmacSha512 => {
            let key = chuoi(name, &args[0], 0, span)?;
            let msg = chuoi(name, &args[1], 1, span)?;
            let mac = hmac_sha512(key.as_bytes(), msg.as_bytes());
            Ok(Value::Str(hex_lower(&mac)))
        }
        StdId::CryptoBlake3 => {
            let s = chuoi(name, &args[0], 0, span)?;
            Ok(Value::Str(blake3_hex(s.as_bytes())))
        }
        StdId::CryptoBlake3Bytes => match bytes_tu_list_result(&args[0]) {
            Ok(bs) => Ok(Value::ok(Value::Str(blake3_hex(&bs)))),
            Err(e) => err_res(name, format!("crypto.blake3_bytes: {e}")),
        },
        StdId::CryptoBlake3Keyed | StdId::CryptoBlake3KeyedBytes => {
            let key = chuoi(name, &args[0], 0, span)?;
            let kb = key.as_bytes();
            let Ok(k): Result<[u8; 32], _> = kb.try_into() else {
                return Ok(err_std(
                    name,
                    format!("`{name}`: khóa phải đúng 32 byte, được {}", kb.len()),
                ));
            };
            if id == StdId::CryptoBlake3Keyed {
                let msg = chuoi(name, &args[1], 1, span)?;
                Ok(Value::ok(Value::Str(blake3_keyed_hex(&k, msg.as_bytes()))))
            } else {
                match bytes_tu_list_result(&args[1]) {
                    Ok(bs) => Ok(Value::ok(Value::Str(blake3_keyed_hex(&k, &bs)))),
                    Err(e) => Ok(err_std(name, format!("`{name}`: {e}"))),
                }
            }
        }
        StdId::CryptoCtEq => {
            let a = chuoi(name, &args[0], 0, span)?;
            let b = chuoi(name, &args[1], 1, span)?;
            Ok(Value::Bool(ct_eq_bytes(a.as_bytes(), b.as_bytes())))
        }
        StdId::CryptoHexEncode => match bytes_tu_list_result(&args[0]) {
            Ok(bs) => Ok(Value::ok(Value::Str(hex_lower(&bs)))),
            Err(e) => err_res(name, format!("crypto.hex_encode: {e}")),
        },
        StdId::CryptoHexDecode => {
            let s = chuoi(name, &args[0], 0, span)?;
            match hex_decode(s) {
                Ok(bs) => Ok(Value::ok(Value::list(
                    bs.into_iter().map(|b| Value::Int(b as i64)).collect(),
                ))),
                Err(e) => err_res(name, format!("crypto.hex_decode: {e}")),
            }
        }
        StdId::CryptoRandomBytes => {
            let n = so(name, &args[0], 0, span)?;
            if !(1..=65536).contains(&n) {
                return err_res(name, format!("{name}: n phải trong 1..=65536, được {n}"));
            }
            if !co_csprng() {
                return Err(khong_host(name, span));
            }
            match doc_ngau_nhien(n as usize) {
                Ok(bs) => Ok(Value::ok(Value::Bytes(bs))),
                Err(e) => err_res(
                    name,
                    format!("{name}: không đọc được nguồn ngẫu nhiên: {e}"),
                ),
            }
        }
        StdId::CryptoRandomToken => {
            let n = so(name, &args[0], 0, span)?;
            if !(1..=65536).contains(&n) {
                return err_res(name, format!("{name}: n phải trong 1..=65536, được {n}"));
            }
            if !co_csprng() {
                return Err(khong_host(name, span));
            }
            match doc_ngau_nhien(n as usize) {
                Ok(bs) => Ok(Value::ok(Value::Str(base64url(&bs)))),
                Err(e) => err_res(
                    name,
                    format!("{name}: không đọc được nguồn ngẫu nhiên: {e}"),
                ),
            }
        }
        StdId::CryptoUuidV4 => {
            if !co_csprng() {
                return Err(khong_host(name, span));
            }
            match doc_ngau_nhien(16) {
                Ok(bs) => {
                    let mut b = [0u8; 16];
                    b.copy_from_slice(&bs);
                    Ok(Value::ok(Value::Str(uuid_v4_tu(&b))))
                }
                Err(e) => err_res(
                    name,
                    format!("{name}: không đọc được nguồn ngẫu nhiên: {e}"),
                ),
            }
        }
        _ => unreachable!("dispatch::crypto::goi chỉ nhận StdId::Crypto*"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **ST-420a (VD-503)** — đường stack `[u8; 64]` cho digest 32 byte phải trùng đường tổng
    /// quát (và trùng đáp án SHA-256 đã biết).
    #[test]
    fn hex_lower_32_byte_khop_duong_tong_quat() {
        let d = Sha256::digest(b"abc");
        let mut tq = String::with_capacity(64);
        const HEX: &[u8; 16] = b"0123456789abcdef";
        for &b in d.as_slice() {
            tq.push(HEX[(b >> 4) as usize] as char);
            tq.push(HEX[(b & 0x0f) as usize] as char);
        }
        assert_eq!(hex_lower(d.as_slice()), tq);
        assert_eq!(
            hex_lower(d.as_slice()),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn sha512_va_hmac_vectors() {
        assert_eq!(
            hex_lower(&Sha512::digest(b"abc")),
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a\
             2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
                .replace(' ', "")
        );
        let mac = hmac_sha512(b"key", b"The quick brown fox jumps over the lazy dog");
        assert_eq!(
            hex_lower(&mac),
            "b42af09057bac1e2d41708e48a902e09b5ff7f12ab428a4fe86653c73dd248fb\
             82f948a549f7b791a5b41915ee4d1ec3935357e4e2317250d0372afa2ebeeb3a"
                .replace(' ', "")
        );
    }

    #[test]
    fn hex_lower_do_dai_khac_van_dung() {
        assert_eq!(hex_lower(&[]), "");
        assert_eq!(hex_lower(&[0x00, 0x0f, 0xff]), "000fff");
        let m = hmac_sha256(b"k", b"m");
        assert_eq!(hex_lower(&m).len(), 64);
    }

    #[test]
    fn base64url_khong_padding() {
        assert_eq!(base64url(b""), "");
        assert_eq!(base64url(&[0x00]), "AA");
        assert_eq!(base64url(&[0xfb, 0xff]), "-_8");
        assert_eq!(base64url(b"ViScript"), "VmlTY3JpcHQ");
    }

    #[test]
    fn uuid_v4_dat_bit_va_chu_thuong() {
        let id = uuid_v4_tu(&[0u8; 16]);
        assert_eq!(id.len(), 36);
        assert_eq!(&id[14..15], "4");
        assert!(matches!(&id[19..20], "8" | "9" | "a" | "b"));
        assert_eq!(id, "00000000-0000-4000-8000-000000000000");
    }

    #[test]
    fn blake3_va_bytes_loi_du_lieu() {
        use vis_hir::stdlib::StdId;
        use vis_syntax::Span;
        let span = Span::default();
        let ok =
            goi(StdId::CryptoBlake3, &[Value::Str("abc".to_string())], span).expect("không trap");
        let Value::Str(ok_hex) = &ok else {
            panic!("phải str")
        };
        assert_eq!(
            ok_hex,
            "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"
        );
        let bytes = goi(
            StdId::CryptoBlake3Bytes,
            &[Value::list(vec![
                Value::Int(97),
                Value::Int(98),
                Value::Int(99),
            ])],
            span,
        )
        .expect("không trap");
        let Value::Enum(e) = &bytes else {
            panic!("phải Result")
        };
        assert_eq!(e.variant.as_ref(), "Ok");
        let Value::Str(hex) = &e.args.as_slice()[0] else {
            panic!("Ok phải chứa str")
        };
        assert_eq!(
            hex,
            "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"
        );
        // Ngoài 0..=255 và phần tử không phải int ⇒ Err(Error) dữ liệu, không trap.
        for bad in [
            Value::list(vec![Value::Int(256)]),
            Value::list(vec![Value::Int(-1)]),
            Value::list(vec![Value::Str("x".to_string())]),
            Value::Str("abc".to_string()),
        ] {
            let v = goi(StdId::CryptoBlake3Bytes, &[bad], span).expect("không trap");
            let Value::Enum(e) = v else {
                panic!("phải Result")
            };
            assert_eq!(e.variant.as_ref(), "Err");
        }
    }

    #[cfg(unix)]
    #[test]
    fn random_bytes_domain_va_token_charset() {
        use vis_hir::stdlib::StdId;
        use vis_syntax::Span;
        let span = Span::default();
        let goi_ok = |id, n| goi(id, &[Value::Int(n)], span).expect("không trap");
        // miền n: 0 và 65537 là Err **dữ liệu**, không trap.
        for n in [0, -1, 65537] {
            let v = goi_ok(StdId::CryptoRandomBytes, n);
            let Value::Enum(e) = v else {
                panic!("phải là Result")
            };
            assert_eq!(e.variant.as_ref(), "Err", "n={n}");
        }
        let v = goi_ok(StdId::CryptoRandomBytes, 16);
        let Value::Enum(e) = v else {
            panic!("phải là Result")
        };
        assert_eq!(e.variant.as_ref(), "Ok");
        let Value::Bytes(a) = &e.args.as_slice()[0] else {
            panic!("phải bytes")
        };
        assert_eq!(a.len(), 16);
        let v2 = goi_ok(StdId::CryptoRandomBytes, 16);
        let Value::Enum(e2) = v2 else {
            panic!("phải là Result")
        };
        let Value::Bytes(b) = &e2.args.as_slice()[0] else {
            panic!("phải bytes")
        };
        assert_ne!(a, b, "hai lần 16 byte phải khác (2^-128)");
        let v = goi_ok(StdId::CryptoRandomToken, 32);
        let Value::Enum(e) = v else {
            panic!("phải là Result")
        };
        let Value::Str(tok) = &e.args.as_slice()[0] else {
            panic!("phải str")
        };
        assert_eq!(tok.len(), 43);
        assert!(tok
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'));
        let v = goi(StdId::CryptoUuidV4, &[], span).expect("không trap");
        let Value::Enum(e) = v else {
            panic!("phải là Result")
        };
        let Value::Str(id) = &e.args.as_slice()[0] else {
            panic!("phải str")
        };
        assert_eq!(id.len(), 36);
        assert_eq!(&id[14..15], "4");
    }
}

#[cfg(test)]
mod tests_st1490 {
    use super::*;

    #[test]
    fn st1490_hex_bang_tra_khop_parity_va_loi() {
        let goc: Vec<u8> = (0u8..=255).collect();
        let h = hex_lower(&goc);
        assert_eq!(h.len(), 512);
        assert_eq!(&h[..8], "00010203");
        assert_eq!(&h[508..], "feff");
        assert_eq!(hex_parse(&h).unwrap(), goc);
        assert_eq!(hex_parse(&h.to_uppercase()).unwrap(), goc);
        assert_eq!(hex_lower(&[]), "");
        assert_eq!(hex_parse("").unwrap(), Vec::<u8>::new());
        assert_eq!(
            hex_parse("0").unwrap_err(),
            (1, "chuỗi hex có độ dài lẻ".to_string())
        );
        assert_eq!(
            hex_parse("0g").unwrap_err(),
            (1, "ký tự hex không hợp lệ".to_string())
        );
        assert_eq!(
            hex_parse("g0").unwrap_err(),
            (0, "ký tự hex không hợp lệ".to_string())
        );
        assert_eq!(
            hex_decode("abc").unwrap_err(),
            "chuỗi hex có độ dài lẻ tại vị trí byte 3"
        );
        assert_eq!(
            hex_decode("00zz").unwrap_err(),
            "ký tự hex không hợp lệ tại vị trí byte 2"
        );
        // Bảng tra: 22 ký tự hợp lệ (10 số + 12 chữ), còn lại 0xFF.
        let mut hop_le = 0usize;
        for b in 0u8..=255 {
            let v = BANG_HEX[b as usize];
            if v != 0xFF {
                hop_le += 1;
                assert!(v < 16);
                assert_eq!(BANG_HEX[b.to_ascii_uppercase() as usize], v);
            }
        }
        assert_eq!(hop_le, 22);
    }
}
