// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1373 (VD-1007/ADR-039)** — `std/compress`: gzip/zlib trên `bytes` bằng `flate2`
//! (`rust_backend`, thuần Rust, 0 unsafe; crate đã có trong workspace).
//!
//! - `compress.gzip_encode`/`gzip_decode`: định dạng gzip (RFC 1952); giải mã dùng
//!   `MultiGzDecoder` để nhận cả nhiều member nối tiếp.
//! - `compress.zlib_encode`/`zlib_decode`: định dạng zlib (RFC 1950).
//! - `compress.deflate_encode`/`deflate_decode` (**ST-1493/VD-1064/ADR-051**): luồng DEFLATE thô
//!   RFC 1951 (không header zlib/gzip, không checksum).
//! - Giải mã giới hạn đầu ra [`COMPRESS_MAX_OUTPUT_BYTES`] (64 MiB) để chống zip-bomb; vượt
//!   trần hoặc dữ liệu hỏng ⇒ `Err(Error)` dữ liệu (không panic, không trap). Đọc từng khối 8 KiB
//!   nên RAM tạm không phụ thuộc kích thước khai báo trong luồng nén.

use super::super::*;
use flate2::read::{DeflateDecoder, MultiGzDecoder, ZlibDecoder};
use flate2::write::{DeflateEncoder, GzEncoder, ZlibEncoder};
use flate2::Compression;
use std::io::{Read, Write};
use vis_core::limits::COMPRESS_MAX_OUTPUT_BYTES;

fn bytes_arg<'a>(args: &'a [Value], ten: &str) -> &'a [u8] {
    match &args[0] {
        Value::Bytes(b) => b,
        other => unreachable!(
            "`{ten}`: đối số 1 đã được kiểm là bytes, được `{}`",
            other.show()
        ),
    }
}

fn nen_gzip(data: &[u8]) -> Result<Vec<u8>, String> {
    let mut enc = GzEncoder::new(Vec::new(), Compression::default());
    enc.write_all(data)
        .map_err(|e| format!("`compress.gzip_encode`: lỗi nén: {e}"))?;
    enc.finish()
        .map_err(|e| format!("`compress.gzip_encode`: lỗi nén: {e}"))
}

fn nen_zlib(data: &[u8]) -> Result<Vec<u8>, String> {
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
    enc.write_all(data)
        .map_err(|e| format!("`compress.zlib_encode`: lỗi nén: {e}"))?;
    enc.finish()
        .map_err(|e| format!("`compress.zlib_encode`: lỗi nén: {e}"))
}

fn nen_deflate(data: &[u8]) -> Result<Vec<u8>, String> {
    let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
    enc.write_all(data)
        .map_err(|e| format!("`compress.deflate_encode`: lỗi nén: {e}"))?;
    enc.finish()
        .map_err(|e| format!("`compress.deflate_encode`: lỗi nén: {e}"))
}

/// Đọc đầu ra giải nén theo khối, dừng ngay khi vượt trần (chống zip-bomb).
fn giai_nen<R: Read>(mut r: R, ten: &str) -> Result<Vec<u8>, String> {
    let gioi_han = COMPRESS_MAX_OUTPUT_BYTES;
    let mut out = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = r
            .read(&mut buf)
            .map_err(|e| format!("`{ten}`: dữ liệu nén hỏng: {e}"))?;
        if n == 0 {
            break;
        }
        if out.len().saturating_add(n) > gioi_han {
            return Err(format!(
                "`{ten}`: đầu ra vượt trần {gioi_han} byte (chống zip-bomb)"
            ));
        }
        out.extend_from_slice(&buf[..n]);
    }
    Ok(out)
}

pub(crate) fn goi(id: StdId, args: &[Value], _span: Span) -> R<Value> {
    let name = id.as_str();
    let data = bytes_arg(args, name);
    let kq: Result<Vec<u8>, String> = match id {
        StdId::CompressGzipEncode => nen_gzip(data),
        StdId::CompressGzipDecode => giai_nen(MultiGzDecoder::new(data), name),
        StdId::CompressZlibEncode => nen_zlib(data),
        StdId::CompressZlibDecode => giai_nen(ZlibDecoder::new(data), name),
        StdId::CompressDeflateEncode => nen_deflate(data),
        StdId::CompressDeflateDecode => giai_nen(DeflateDecoder::new(data), name),
        _ => unreachable!("dispatch::compress::goi nhận nhầm `{name}`"),
    };
    match kq {
        Ok(b) => Ok(Value::ok(Value::Bytes(b))),
        Err(m) => Ok(err_std(name, m)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::read::GzDecoder;

    fn goi_ok(id: StdId, data: &[u8]) -> Vec<u8> {
        match goi(id, &[Value::Bytes(data.to_vec())], Span::new(0, 0)).unwrap() {
            Value::Enum(e) if e.variant == "Ok" => match &e.args[0] {
                Value::Bytes(b) => b.clone(),
                other => panic!("Ok phải chứa bytes, được {other:?}"),
            },
            other => panic!("phải Ok(bytes), được {other:?}"),
        }
    }

    fn goi_err(id: StdId, data: &[u8]) -> String {
        match goi(id, &[Value::Bytes(data.to_vec())], Span::new(0, 0)).unwrap() {
            Value::Enum(e) if e.variant == "Err" => match &e.args[0] {
                Value::Record(r) => r.fields[0].1.show(),
                other => panic!("Err phải chứa Error, được {other:?}"),
            },
            other => panic!("phải Err(Error), được {other:?}"),
        }
    }

    #[test]
    fn gzip_roundtrip_rong_va_tieng_viet() {
        for data in [
            b"".as_slice(),
            b"hello world".as_slice(),
            "Tiếng Việt có dấu — 🇻🇳".as_bytes(),
        ] {
            let nen = goi_ok(StdId::CompressGzipEncode, data);
            // Header gzip magic 1f 8b.
            assert!(nen.starts_with(&[0x1f, 0x8b]), "thiếu magic gzip");
            let giai = goi_ok(StdId::CompressGzipDecode, &nen);
            assert_eq!(giai, data);
        }
    }

    #[test]
    fn zlib_roundtrip() {
        let data = b"ViScript std/compress zlib";
        let nen = goi_ok(StdId::CompressZlibEncode, data);
        assert_eq!(goi_ok(StdId::CompressZlibDecode, &nen), data);
    }

    #[test]
    fn decode_du_lieu_hong_tra_err_khong_panic() {
        for id in [StdId::CompressGzipDecode, StdId::CompressZlibDecode] {
            for bad in [
                b"".as_slice(),
                b"khong phai gzip".as_slice(),
                &[0x1f, 0x8b, 0x08],
            ] {
                let msg = goi_err(id, bad);
                assert!(
                    msg.contains("dữ liệu nén hỏng"),
                    "{id:?} phải nêu lỗi dữ liệu nén: {msg}"
                );
            }
        }
        // Header gzip hợp lệ nhưng CRC/thân hỏng (cắt cụt) vẫn Err, không panic.
        let nen = goi_ok(StdId::CompressGzipEncode, b"abcdef");
        let cut = &nen[..nen.len() - 4];
        let msg = goi_err(StdId::CompressGzipDecode, cut);
        assert!(msg.contains("dữ liệu nén hỏng"), "{msg}");
    }

    #[test]
    fn vuot_tran_chong_zip_bomb_tra_err() {
        // Nén 65 MiB số 0 (đầu ra vượt trần 64 MiB) — nén nhỏ, giải nén phải dừng và Err.
        let goc = vec![0u8; COMPRESS_MAX_OUTPUT_BYTES + 1];
        let nen = nen_gzip(&goc).expect("nén được");
        assert!(
            nen.len() < 1024 * 1024,
            "dữ liệu nén phải nhỏ: {}",
            nen.len()
        );
        let msg = goi_err(StdId::CompressGzipDecode, &nen);
        assert!(msg.contains("vượt trần"), "phải báo vượt trần: {msg}");
        // Đúng bằng trần vẫn giải nén thành công.
        let vua = vec![0u8; COMPRESS_MAX_OUTPUT_BYTES];
        let nen_vua = nen_gzip(&vua).expect("nén được");
        let giai = goi_ok(StdId::CompressGzipDecode, &nen_vua);
        assert_eq!(giai.len(), COMPRESS_MAX_OUTPUT_BYTES);
    }

    #[test]
    fn deflate_roundtrip_rong_tieng_viet_emoji_va_loi() {
        for data in [
            b"".as_slice(),
            b"hello world".as_slice(),
            "ViScript deflate tiếng Việt — 🇻🇳".as_bytes(),
            &[0u8, 255, 128, 1, 2, 3],
        ] {
            let nen = goi_ok(StdId::CompressDeflateEncode, data);
            // Không header gzip (1f 8b) hay zlib (78 ...): DEFLATE thô.
            assert!(
                !nen.starts_with(&[0x1f, 0x8b]),
                "deflate không được có magic gzip"
            );
            let giai = goi_ok(StdId::CompressDeflateDecode, &nen);
            assert_eq!(giai, data);
        }
        for bad in [
            b"".as_slice(),
            b"khong phai deflate".as_slice(),
            &[0xff, 0xff, 0xff],
        ] {
            let msg = goi_err(StdId::CompressDeflateDecode, bad);
            assert!(
                msg.contains("dữ liệu nén hỏng"),
                "deflate hỏng phải nêu lỗi dữ liệu nén: {msg}"
            );
        }
    }

    #[test]
    fn deflate_vuot_tran_va_khong_nhan_cheo_dinh_dang() {
        let goc = vec![0u8; COMPRESS_MAX_OUTPUT_BYTES + 1];
        let nen = nen_deflate(&goc).expect("nén được");
        assert!(nen.len() < 1024 * 1024, "deflate phải nhỏ: {}", nen.len());
        let msg = goi_err(StdId::CompressDeflateDecode, &nen);
        assert!(msg.contains("vượt trần"), "phải báo vượt trần: {msg}");
        // gzip/zlib không phải DEFLATE thô: decode deflate phải Err, không panic.
        let gz = nen_gzip(b"abc").unwrap();
        let zl = nen_zlib(b"abc").unwrap();
        assert!(goi_err(StdId::CompressDeflateDecode, &gz).contains("dữ liệu nén hỏng"));
        assert!(goi_err(StdId::CompressDeflateDecode, &zl).contains("dữ liệu nén hỏng"));
        let df = nen_deflate(b"abc").unwrap();
        assert!(goi_err(StdId::CompressGzipDecode, &df).contains("dữ liệu nén hỏng"));
        assert!(goi_err(StdId::CompressZlibDecode, &df).contains("dữ liệu nén hỏng"));
    }

    #[test]
    fn multi_member_gzip_va_kiem_cheo_zlib_decoder() {
        let mut hai = nen_gzip(b"mot ").unwrap();
        hai.extend_from_slice(&nen_gzip(b"hai").unwrap());
        assert_eq!(goi_ok(StdId::CompressGzipDecode, &hai), b"mot hai");
        // GzDecoder đơn không nhận member 2 — đảm bảo ta dùng MultiGzDecoder.
        let mot = nen_gzip(b"x").unwrap();
        let mut doc = Vec::new();
        GzDecoder::new(&hai[..])
            .read_to_end(&mut doc)
            .expect("member đầu");
        assert_eq!(doc, b"mot ");
        assert!(!mot.is_empty());
    }
}
