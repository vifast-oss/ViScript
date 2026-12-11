// SPDX-License-Identifier: MIT OR Apache-2.0
use sha2::{Digest, Sha256, Sha512};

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
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

fn err_res(msg: String) -> R<Value> {
    Ok(Value::err(Value::ban_ghi_error(msg, None)))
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
pub(crate) fn hex_parse(s: &str) -> Result<Vec<u8>, (usize, String)> {
    let bytes = s.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return Err((bytes.len(), "chuỗi hex có độ dài lẻ".to_string()));
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0usize;
    while i < bytes.len() {
        let hi = hex_val(bytes[i]).ok_or_else(|| (i, "ký tự hex không hợp lệ".to_string()))?;
        let lo =
            hex_val(bytes[i + 1]).ok_or_else(|| (i + 1, "ký tự hex không hợp lệ".to_string()))?;
        out.push((hi << 4) | lo);
        i += 2;
    }
    Ok(out)
}

fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    hex_parse(s).map_err(|(pos, e)| format!("{e} tại vị trí byte {pos}"))
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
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
            Err(e) => err_res(format!("crypto.sha256_bytes: {e}")),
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
            Err(e) => err_res(format!("crypto.sha512_bytes: {e}")),
        },
        StdId::CryptoHmacSha512 => {
            let key = chuoi(name, &args[0], 0, span)?;
            let msg = chuoi(name, &args[1], 1, span)?;
            let mac = hmac_sha512(key.as_bytes(), msg.as_bytes());
            Ok(Value::Str(hex_lower(&mac)))
        }
        StdId::CryptoCtEq => {
            let a = chuoi(name, &args[0], 0, span)?;
            let b = chuoi(name, &args[1], 1, span)?;
            Ok(Value::Bool(ct_eq_bytes(a.as_bytes(), b.as_bytes())))
        }
        StdId::CryptoHexEncode => match bytes_tu_list_result(&args[0]) {
            Ok(bs) => Ok(Value::ok(Value::Str(hex_lower(&bs)))),
            Err(e) => err_res(format!("crypto.hex_encode: {e}")),
        },
        StdId::CryptoHexDecode => {
            let s = chuoi(name, &args[0], 0, span)?;
            match hex_decode(s) {
                Ok(bs) => Ok(Value::ok(Value::list(
                    bs.into_iter().map(|b| Value::Int(b as i64)).collect(),
                ))),
                Err(e) => err_res(format!("crypto.hex_decode: {e}")),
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
}
