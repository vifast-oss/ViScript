// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-702 (VD-753)** — `std.hash`: checksum không mật mã.
//!
//! `crc32` là **CRC-32/ISO-HDLC** (IEEE 802.3, đa thức `0xEDB88320`, reflected):
//! đúng giá trị của Python `zlib.crc32`, Go `crc32.ChecksumIEEE`, C# `Crc32`.
//! Kết quả trả `int` **không dấu** trong `0..=4_294_967_295` (luôn dương trong `i64`).
//! Không dùng cho bảo mật — chỉ kiểm tra toàn vẹn/tải file/cache key.

use super::super::*;

/// Bảng CRC-32 dựng lúc biên dịch (256 mục).
const CRC32_TABLE: [u32; 256] = {
    let mut t = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        t[i] = c;
        i += 1;
    }
    t
};

/// CRC-32 IEEE của dãy byte (phần bù đầu/cuối theo chuẩn).
pub(crate) fn crc32(bs: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in bs {
        c = CRC32_TABLE[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    !c
}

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

pub(crate) fn goi(id: StdId, args: &[Value], _span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::HashCrc32 => Ok(Value::Int(crc32(bytes_arg(args, 0, name)) as i64)),
        _ => unreachable!("dispatch::hash nhận nhầm `{name}`"),
    }
}

#[cfg(test)]
mod tests {
    use super::crc32;

    #[test]
    fn crc32_vector_chuan() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(
            crc32(b"The quick brown fox jumps over the lazy dog"),
            0x414F_A339
        );
        assert_eq!(crc32(&[0u8; 32]), 0x190A_55AD);
    }
}
