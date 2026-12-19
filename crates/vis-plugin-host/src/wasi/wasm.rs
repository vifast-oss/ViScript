// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-307/ST-1384 (ADR-040)** — kiểm cấu trúc tĩnh trên byte wasm: magic/version, export
//! `_start` + đúng một marker ABI `vis_plugin_abi_v{1,2,3}`, và kiểm tĩnh `memory_max` từ
//! section 5 (memory) theo manifest ABI v3.
//!
//! Chỉ đọc byte, LEB128 có kiểm biên, tuyệt đối không panic trên dữ liệu người dùng.
//! `memory_max` là **kiểm tĩnh** (memory min/khai báo của module không vượt trần); runtime WASI
//! ngoài không bị can thiệp bộ nhớ động (non-goal, ghi rõ trong `manifest.rs`).

use vis_plugin_abi::{
    abi_duoc_ho_tro, Error, Result, VIS_PLUGIN_ABI_V1, VIS_PLUGIN_ABI_V2, VIS_PLUGIN_ABI_V3,
};

/// Tiền tố export marker ABI trên byte wasm.
pub const ABI_EXPORT_PREFIX: &str = "vis_plugin_abi_v";

/// Kích thước một trang bộ nhớ wasm (byte).
pub const WASM_PAGE_BYTES: u64 = 65_536;

fn kiem_header(wasm: &[u8]) -> Result<()> {
    if wasm.len() < 8 || &wasm[0..4] != b"\0asm" {
        return Err(Error::new(
            "VS0501",
            "không phải tệp wasm (thiếu magic `\\0asm`)",
        ));
    }
    let version = u32::from_le_bytes([wasm[4], wasm[5], wasm[6], wasm[7]]);
    if version != 1 {
        return Err(Error::new(
            "VS0501",
            format!("phiên bản wasm {version} không hỗ trợ (cần 1)"),
        ));
    }
    Ok(())
}

/// Kiểm **trên byte wasm** trước khi chạy: magic/version, export `_start`, đúng một marker ABI
/// v1/v2/v3. Trả số ABI đã đọc để đối chiếu với handshake/manifest.
pub(crate) fn kiem_wasm_abi(wasm: &[u8]) -> Result<u32> {
    let exports = doc_export(wasm)?;
    let mut abi: Option<u32> = None;
    let mut co_start = false;
    for (ten, kind) in exports {
        if ten == "_start" && kind == 0 {
            co_start = true;
        }
        if let Some(rest) = ten.strip_prefix(ABI_EXPORT_PREFIX) {
            let n = rest.parse::<u32>().map_err(|_| {
                Error::new(
                    "VS0501",
                    format!("export marker ABI lạ `{ten}` (cần `{ABI_EXPORT_PREFIX}1|2|3`)"),
                )
            })?;
            if abi.is_some() {
                return Err(Error::new(
                    "VS0501",
                    format!("plugin có nhiều export `{ABI_EXPORT_PREFIX}*` — không rõ ABI"),
                ));
            }
            abi = Some(n);
        }
    }
    if !co_start {
        return Err(Error::new(
            "VS0501",
            "không phải plugin WASI: thiếu export `_start` (WASI command)",
        ));
    }
    let abi = abi.ok_or_else(|| {
        Error::new(
            "VS0501",
            format!(
                "không phải plugin ViScript: thiếu export `{ABI_EXPORT_PREFIX}1`, `{ABI_EXPORT_PREFIX}2` hoặc `{ABI_EXPORT_PREFIX}3` (mới nhất `VIS_PLUGIN_ABI_V3={VIS_PLUGIN_ABI_V3}`)"
            ),
        )
    })?;
    if !abi_duoc_ho_tro(abi) {
        return Err(Error::new(
            "VS0501",
            format!(
                "ABI plugin v{abi} không hỗ trợ (hỗ trợ `VIS_PLUGIN_ABI_V1={VIS_PLUGIN_ABI_V1}`, `VIS_PLUGIN_ABI_V2={VIS_PLUGIN_ABI_V2}`, `VIS_PLUGIN_ABI_V3={VIS_PLUGIN_ABI_V3}`)"
            ),
        ));
    }
    Ok(abi)
}

/// Đọc bảng export của wasm (section 7) — LEB128 có kiểm biên, không panic.
fn doc_export(wasm: &[u8]) -> Result<Vec<(String, u8)>> {
    kiem_header(wasm)?;
    let mut i = 8usize;
    let mut ra = Vec::new();
    while i < wasm.len() {
        let id = wasm[i];
        i += 1;
        let (size, ni) = leb(wasm, i)?;
        i = ni;
        let end = i
            .checked_add(size)
            .ok_or_else(|| Error::new("VS0501", "wasm hỏng: kích thước section tràn"))?;
        if end > wasm.len() {
            return Err(Error::new("VS0501", "wasm hỏng: section vượt quá tệp"));
        }
        if id == 7 {
            let mut j = i;
            let (count, nj) = leb(wasm, j)?;
            j = nj;
            for _ in 0..count {
                let (nlen, nj2) = leb(wasm, j)?;
                j = nj2;
                let ten_end = j
                    .checked_add(nlen)
                    .ok_or_else(|| Error::new("VS0501", "wasm hỏng: tên export tràn"))?;
                if ten_end > end {
                    return Err(Error::new("VS0501", "wasm hỏng: tên export vượt section"));
                }
                let ten = std::str::from_utf8(&wasm[j..ten_end])
                    .map_err(|_| Error::new("VS0501", "wasm hỏng: tên export không UTF-8"))?
                    .to_string();
                j = ten_end;
                if j >= end {
                    return Err(Error::new("VS0501", "wasm hỏng: export thiếu kind"));
                }
                let kind = wasm[j];
                j += 1;
                let (_, nj3) = leb(wasm, j)?;
                j = nj3;
                if j > end {
                    return Err(Error::new("VS0501", "wasm hỏng: export vượt section"));
                }
                ra.push((ten, kind));
            }
        }
        i = end;
    }
    Ok(ra)
}

fn leb(b: &[u8], mut i: usize) -> Result<(usize, usize)> {
    let mut ra = 0usize;
    let mut shift = 0u32;
    loop {
        let x = *b
            .get(i)
            .ok_or_else(|| Error::new("VS0501", "wasm hỏng: LEB128 cụt"))?;
        i += 1;
        // **ST-1130**: chặn tràn trước khi OR (chunk vượt phần bit còn lại của usize).
        let chunk = (x & 0x7f) as usize;
        if shift >= usize::BITS || chunk > (usize::MAX >> shift) {
            return Err(Error::new("VS0501", "wasm hỏng: LEB128 tràn"));
        }
        ra |= chunk << shift;
        if x & 0x80 == 0 {
            return Ok((ra, i));
        }
        shift += 7;
        if shift >= usize::BITS {
            return Err(Error::new("VS0501", "wasm hỏng: LEB128 quá dài"));
        }
    }
}

fn doc_trang(gia: usize, ten: &str) -> Result<u64> {
    let n = u64::try_from(gia)
        .map_err(|_| Error::new("VS0501", format!("wasm hỏng: {ten} vượt miền u64")))?;
    Ok(n)
}

fn byte_bo_nho(trang: u64, ten: &str) -> Result<u64> {
    trang
        .checked_mul(WASM_PAGE_BYTES)
        .ok_or_else(|| Error::new("VS0501", format!("wasm hỏng: {ten} tràn byte")))
}

/// **ABI v3**: kiểm **tĩnh** bộ nhớ tuyến tính của wasm theo `memory_max` (byte) trong manifest.
/// Từ chối nếu memory tối thiểu hoặc max khai báo của module vượt trần; không can thiệp runtime.
pub(crate) fn kiem_bo_nho_wasm(wasm: &[u8], memory_max: Option<u64>) -> Result<()> {
    let Some(tran) = memory_max else {
        return Ok(());
    };
    kiem_header(wasm)?;
    let mut i = 8usize;
    while i < wasm.len() {
        let id = wasm[i];
        i += 1;
        let (size, ni) = leb(wasm, i)?;
        i = ni;
        let end = i
            .checked_add(size)
            .ok_or_else(|| Error::new("VS0501", "wasm hỏng: kích thước section tràn"))?;
        if end > wasm.len() {
            return Err(Error::new("VS0501", "wasm hỏng: section vượt quá tệp"));
        }
        if id == 5 {
            let sec = &wasm[i..end];
            let mut j = 0usize;
            let (count, nj) = leb(sec, j)?;
            j = nj;
            for _ in 0..count {
                let (flags, nj) = leb(sec, j)?;
                j = nj;
                if flags > 3 {
                    return Err(Error::new(
                        "VS0501",
                        format!("wasm hỏng: memory flags {flags} không hỗ trợ"),
                    ));
                }
                let (min, nj) = leb(sec, j)?;
                j = nj;
                let min_byte = byte_bo_nho(doc_trang(min, "memory min")?, "memory min")?;
                let max = if flags & 1 != 0 {
                    let (m, nj) = leb(sec, j)?;
                    j = nj;
                    Some(byte_bo_nho(doc_trang(m, "memory max")?, "memory max")?)
                } else {
                    None
                };
                if min_byte > tran {
                    return Err(Error::new(
                        "VS0501",
                        format!(
                            "plugin cần bộ nhớ tối thiểu {min_byte} byte > `memory_max={tran}` trong manifest (kiểm tĩnh)"
                        ),
                    ));
                }
                if let Some(mx) = max {
                    if mx > tran {
                        return Err(Error::new(
                            "VS0501",
                            format!(
                                "wasm khai báo memory max {mx} byte > `memory_max={tran}` trong manifest (kiểm tĩnh)"
                            ),
                        ));
                    }
                }
            }
            if j > sec.len() {
                return Err(Error::new("VS0501", "wasm hỏng: memory vượt section"));
            }
        }
        i = end;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enc_leb(mut n: u32, out: &mut Vec<u8>) {
        loop {
            let mut b = (n & 0x7f) as u8;
            n >>= 7;
            if n != 0 {
                b |= 0x80;
            }
            out.push(b);
            if n == 0 {
                break;
            }
        }
    }

    fn wasm_export(names: &[&str]) -> Vec<u8> {
        // minimal wasm: header + export section
        let mut b = vec![0x00, b'a', b's', b'm', 1, 0, 0, 0];
        let mut sec = Vec::new();
        sec.push(names.len() as u8); // count (small)
        for (i, n) in names.iter().enumerate() {
            sec.push(n.len() as u8);
            sec.extend_from_slice(n.as_bytes());
            sec.push(0); // kind func
            sec.push(i as u8); // index (small)
        }
        b.push(7); // export section id
        b.push(sec.len() as u8); // section size (small)
        b.extend_from_slice(&sec);
        b
    }

    fn wasm_memory(min_pages: u32, max_pages: Option<u32>) -> Vec<u8> {
        let mut b = vec![0x00, b'a', b's', b'm', 1, 0, 0, 0];
        let mut sec = Vec::new();
        sec.push(1u8); // count
        if max_pages.is_some() {
            sec.push(1u8);
        } else {
            sec.push(0u8);
        }
        enc_leb(min_pages, &mut sec);
        if let Some(m) = max_pages {
            enc_leb(m, &mut sec);
        }
        b.push(5); // memory section id
        let mut len = Vec::new();
        enc_leb(sec.len() as u32, &mut len);
        b.extend_from_slice(&len);
        b.extend_from_slice(&sec);
        b
    }

    #[test]
    fn leb_tran_khong_cat_vong() {
        assert_eq!(leb(&[0x05], 0).unwrap(), (5, 1));
        assert_eq!(leb(&[0x81, 0x00], 0).unwrap(), (1, 2));
        assert!(leb(&[0x80], 0).is_err());
        // 9 byte 0x80 + chunk 2 tại shift 63 => tràn (2^64 + …) phải Err.
        let mut tran = vec![0x80u8; 9];
        tran.push(0x02);
        let e = leb(&tran, 0).unwrap_err();
        assert!(format!("{e}").contains("LEB128"), "{e}");
        #[cfg(target_pointer_width = "64")]
        {
            let mut max = vec![0xFFu8; 9];
            max.push(0x01);
            assert_eq!(leb(&max, 0).unwrap().0, usize::MAX);
        }
    }

    #[test]
    fn kiem_wasm_abi_nhan_v1_v2_v3_va_tu_choi_la_marker_da() {
        for (n, ten) in [
            (1u32, "vis_plugin_abi_v1"),
            (2u32, "vis_plugin_abi_v2"),
            (3u32, "vis_plugin_abi_v3"),
        ] {
            let wasm = wasm_export(&["_start", ten]);
            assert_eq!(kiem_wasm_abi(&wasm).expect("ABI hỗ trợ"), n);
        }
        let v99 = wasm_export(&["_start", "vis_plugin_abi_v99"]);
        let e = kiem_wasm_abi(&v99).expect_err("v99 phải bị từ chối");
        let msg = format!("{e}");
        assert!(msg.contains("VS0501"));
        assert!(msg.contains("VIS_PLUGIN_ABI_V3"), "{msg}");

        let trung = wasm_export(&["_start", "vis_plugin_abi_v1", "vis_plugin_abi_v3"]);
        let e = kiem_wasm_abi(&trung).expect_err("marker đa phải bị từ chối");
        assert!(format!("{e}").contains("nhiều export"), "{e}");

        let la = wasm_export(&["_start", "vis_plugin_abi_vx"]);
        let e = kiem_wasm_abi(&la).expect_err("marker lạ phải bị từ chối");
        assert!(format!("{e}").contains("marker ABI lạ"), "{e}");

        let thieu = wasm_export(&["_start"]);
        let e = kiem_wasm_abi(&thieu).expect_err("thiếu marker phải bị từ chối");
        assert!(format!("{e}").contains("VIS_PLUGIN_ABI_V3"), "{e}");

        let khong_start = wasm_export(&["vis_plugin_abi_v3"]);
        let e = kiem_wasm_abi(&khong_start).expect_err("thiếu _start phải bị từ chối");
        assert!(format!("{e}").contains("_start"), "{e}");
    }

    #[test]
    fn kiem_bo_nho_wasm_tinh_dung_bien_min_max() {
        let w17 = wasm_memory(17, None); // 17 trang = 1_114_112 byte
        assert!(kiem_bo_nho_wasm(&w17, None).is_ok());
        assert!(kiem_bo_nho_wasm(&w17, Some(2 * 1024 * 1024)).is_ok());
        assert!(kiem_bo_nho_wasm(&w17, Some(17 * WASM_PAGE_BYTES)).is_ok());
        let e = kiem_bo_nho_wasm(&w17, Some(1_000_000)).expect_err("thiếu bộ nhớ phải từ chối");
        assert_eq!(e.code, "VS0501", "{e}");
        assert!(e.message.contains("memory_max=1000000"), "{e}");
        assert!(e.message.contains("bộ nhớ"), "{e}");

        let co_max = wasm_memory(17, Some(100)); // max 100 trang = 6_553_600 byte
        assert!(kiem_bo_nho_wasm(&co_max, Some(7_000_000)).is_ok());
        let e = kiem_bo_nho_wasm(&co_max, Some(2 * 1024 * 1024)).expect_err("max vượt trần");
        assert!(e.message.contains("memory max"), "{e}");
    }

    #[test]
    fn kiem_bo_nho_wasm_section_hong_khong_panic() {
        // Header hợp lệ + section 5 khai 1 memory nhưng payload cụt.
        let mut b = vec![0x00, b'a', b's', b'm', 1, 0, 0, 0, 5, 1, 1];
        let e = kiem_bo_nho_wasm(&b, Some(1024)).expect_err("section hỏng phải VS0501");
        assert_eq!(e.code, "VS0501", "{e}");
        // Section vượt tệp.
        b = vec![0x00, b'a', b's', b'm', 1, 0, 0, 0, 5, 100, 0];
        let e = kiem_bo_nho_wasm(&b, Some(1024)).expect_err("section vượt tệp");
        assert!(e.message.contains("section vượt"), "{e}");
        // Không phải wasm.
        let e = kiem_bo_nho_wasm(b"khong-phai-wasm", Some(1024)).expect_err("header sai");
        assert!(e.message.contains("magic"), "{e}");
    }
}
