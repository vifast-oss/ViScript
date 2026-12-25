// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1373 (VD-1007/ADR-039)** — `std/compress`: gzip/zlib trên `bytes` bằng `flate2`
//! (`rust_backend`, thuần Rust, 0 unsafe; crate đã có trong workspace).
//!
//! - `compress.gzip_encode`/`gzip_decode`: định dạng gzip (RFC 1952); giải mã dùng
//!   `MultiGzDecoder` để nhận cả nhiều member nối tiếp.
//! - `compress.zlib_encode`/`zlib_decode`: định dạng zlib (RFC 1950).
//! - `compress.deflate_encode`/`deflate_decode` (**ST-1493/VD-1064/ADR-051**): luồng DEFLATE thô
//!   RFC 1951 (không header zlib/gzip, không checksum).
//! - `compress.{gzip,zlib,deflate}_encode_level(bytes, level)` (**ST-1496/VD-1066/ADR-052**):
//!   như các hàm `*_encode` nhưng chọn mức nén `level` trong `0..=9`; ngoài khoảng ⇒ `Err(Error)`
//!   dữ liệu (không panic/trap).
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

fn level_arg(args: &[Value], ten: &str) -> Result<u32, String> {
    match args.get(1) {
        Some(Value::Int(n)) if (0..=9).contains(n) => Ok(*n as u32),
        Some(Value::Int(_)) => Err(format!("`{ten}`: mức nén phải trong 0..=9")),
        Some(other) => unreachable!(
            "`{ten}`: đối số 2 đã được kiểm là int, được `{}`",
            other.show()
        ),
        None => unreachable!("`{ten}`: thiếu đối số 2 int"),
    }
}

fn nen_gzip_voi(data: &[u8], comp: Compression, ten: &str) -> Result<Vec<u8>, String> {
    let mut enc = GzEncoder::new(Vec::new(), comp);
    enc.write_all(data)
        .map_err(|e| format!("`{ten}`: lỗi nén: {e}"))?;
    enc.finish().map_err(|e| format!("`{ten}`: lỗi nén: {e}"))
}

fn nen_zlib_voi(data: &[u8], comp: Compression, ten: &str) -> Result<Vec<u8>, String> {
    let mut enc = ZlibEncoder::new(Vec::new(), comp);
    enc.write_all(data)
        .map_err(|e| format!("`{ten}`: lỗi nén: {e}"))?;
    enc.finish().map_err(|e| format!("`{ten}`: lỗi nén: {e}"))
}

fn nen_deflate_voi(data: &[u8], comp: Compression, ten: &str) -> Result<Vec<u8>, String> {
    let mut enc = DeflateEncoder::new(Vec::new(), comp);
    enc.write_all(data)
        .map_err(|e| format!("`{ten}`: lỗi nén: {e}"))?;
    enc.finish().map_err(|e| format!("`{ten}`: lỗi nén: {e}"))
}

fn nen_gzip(data: &[u8]) -> Result<Vec<u8>, String> {
    nen_gzip_voi(data, Compression::default(), "compress.gzip_encode")
}

fn nen_zlib(data: &[u8]) -> Result<Vec<u8>, String> {
    nen_zlib_voi(data, Compression::default(), "compress.zlib_encode")
}

fn nen_deflate(data: &[u8]) -> Result<Vec<u8>, String> {
    nen_deflate_voi(data, Compression::default(), "compress.deflate_encode")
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
        StdId::CompressGzipEncodeLevel => {
            level_arg(args, name).and_then(|lv| nen_gzip_voi(data, Compression::new(lv), name))
        }
        StdId::CompressZlibEncodeLevel => {
            level_arg(args, name).and_then(|lv| nen_zlib_voi(data, Compression::new(lv), name))
        }
        StdId::CompressDeflateEncodeLevel => {
            level_arg(args, name).and_then(|lv| nen_deflate_voi(data, Compression::new(lv), name))
        }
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

    fn goi_ok_level(id: StdId, data: &[u8], level: i64) -> Vec<u8> {
        match goi(
            id,
            &[Value::Bytes(data.to_vec()), Value::Int(level)],
            Span::new(0, 0),
        )
        .unwrap()
        {
            Value::Enum(e) if e.variant == "Ok" => match &e.args[0] {
                Value::Bytes(b) => b.clone(),
                other => panic!("Ok phải chứa bytes, được {other:?}"),
            },
            other => panic!("phải Ok(bytes), được {other:?}"),
        }
    }

    fn goi_err_level(id: StdId, data: &[u8], level: i64) -> String {
        match goi(
            id,
            &[Value::Bytes(data.to_vec()), Value::Int(level)],
            Span::new(0, 0),
        )
        .unwrap()
        {
            Value::Enum(e) if e.variant == "Err" => match &e.args[0] {
                Value::Record(r) => r.fields[0].1.show(),
                other => panic!("Err phải chứa Error, được {other:?}"),
            },
            other => panic!("phải Err(Error), được {other:?}"),
        }
    }

    #[test]
    fn encode_level_roundtrip_muc_0_1_6_9_va_mac_dinh() {
        let data = b"ViScript encode_level tieng Viet --- 0123456789 ".repeat(8);
        for (enc, dec, mac_dinh) in [
            (
                StdId::CompressGzipEncodeLevel,
                StdId::CompressGzipDecode,
                StdId::CompressGzipEncode,
            ),
            (
                StdId::CompressZlibEncodeLevel,
                StdId::CompressZlibDecode,
                StdId::CompressZlibEncode,
            ),
            (
                StdId::CompressDeflateEncodeLevel,
                StdId::CompressDeflateDecode,
                StdId::CompressDeflateEncode,
            ),
        ] {
            let mac = goi_ok(mac_dinh, &data);
            for level in [0i64, 1, 6, 9] {
                let nen = goi_ok_level(enc, &data, level);
                assert_eq!(goi_ok(dec, &nen), data, "roundtrip {enc:?} mức {level}");
                if level == 6 {
                    assert_eq!(nen, mac, "mức 6 phải khớp *_encode mặc định cho {enc:?}");
                }
            }
            // Mức 0 (stored) không nhỏ hơn mức 9 trên dữ liệu lặp.
            let l0 = goi_ok_level(enc, &data, 0);
            let l9 = goi_ok_level(enc, &data, 9);
            assert!(
                l9.len() < l0.len(),
                "{enc:?}: mức 9 phải nhỏ hơn mức 0 ({} vs {})",
                l9.len(),
                l0.len()
            );
        }
    }

    #[test]
    fn encode_level_ngoai_khoang_tra_err_khong_panic() {
        for id in [
            StdId::CompressGzipEncodeLevel,
            StdId::CompressZlibEncodeLevel,
            StdId::CompressDeflateEncodeLevel,
        ] {
            for bad in [-1i64, 10, 100, i64::MAX, i64::MIN] {
                let msg = goi_err_level(id, b"abc", bad);
                assert!(
                    msg.contains("mức nén phải trong 0..=9"),
                    "{id:?} mức {bad}: {msg}"
                );
            }
            for ok in [0i64, 9] {
                let _ = goi_ok_level(id, b"abc", ok);
            }
        }
    }
}
