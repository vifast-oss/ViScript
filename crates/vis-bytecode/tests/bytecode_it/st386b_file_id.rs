// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-386b / VD-435 §1 W2 (Sóng 75)** — fuzz + ca biên VBC1 cho **bảng span / `Span.file_id`**
//! (nợ #99, ST-367a). Bổ sung `decode_neg.rs` (lỗi cụ thể) và `roundtrip.rs` (một ca song sinh):
//! ở đây tấn công **đúng vùng byte** của mỗi span — đặc biệt 2 byte `file_id` cuối — bằng cắt cụt,
//! giá trị biên (`0`, `1`, `0x7FFF`, `u16::MAX`) và đột biến ngẫu nhiên.
//!
//! Bất biến: `decode` và `verify`/`need_stack` **không panic** trên mọi byte stream, kể cả hỏng.
//! `verify` có quyền trả `Err` (chẳng hạn `SpanMismatch`) — chỉ `panic` mới là lỗi ở đây.

use std::panic::{catch_unwind, AssertUnwindSafe};

use vis_bytecode::decode::{decode, DecodeError};
use vis_bytecode::verify::{verify, VerifyError};
use vis_bytecode::{encode, need_stack, Const, Func, Instr, Module, Span, HASH_LEN, VERSION};

/// Chạy `f`, biến `panic` thành thông điệp rõ — `catch_unwind` trả `Box<dyn Any>` không có
/// `Debug`, nên dùng `unwrap_or_else(|_| panic!)` thay vì `.expect()`.
fn khong_panic<T>(f: impl FnOnce() -> T, msg: &str) -> T {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| panic!("{msg}"))
}

/// Module 1 hàm, `ids.len()` lệnh / `ids.len()` span — span thứ `i` mang `file_id = ids[i]`.
/// Kết thúc bằng `Return`; các lệnh trước là `PushUnit` nên `need_stack` luôn hợp lệ.
fn module_file(ids: &[u16]) -> Module {
    assert!(
        ids.len() >= 2,
        "cần ít nhất 2 span để có PushUnit trước Return"
    );
    let mut code = vec![Instr::PushUnit; ids.len() - 1];
    code.push(Instr::Return);
    let spans: Vec<Span> = ids
        .iter()
        .enumerate()
        .map(|(i, &file_id)| Span {
            start: i as u32,
            end: i as u32 + 1,
            file_id,
        })
        .collect();
    Module {
        version: VERSION,
        source_hash: [0xA5u8; HASH_LEN],
        consts: vec![Const {
            kind: 0,
            text: "1".into(),
        }],
        funcs: vec![Func {
            name: "main".into(),
            arity: 0,
            nparams: 0,
            nlocals: 0,
            max_stack: ids.len() as u16,
            code,
            spans,
        }],
        entry: 0,
    }
}

/// Vị trí 2 byte `file_id` của mỗi span trong byte stream `encode(module_file(ids))`.
///
/// Module chỉ có **một** hàm: `entry: u32` là 4 byte cuối, ngay trước đó là `n_spans: u32` +
/// `n` span, mỗi span `start u32 + end u32 + file_id u16 = 10 byte`.
fn vi_tri_file_id(b: &[u8], n: usize) -> Vec<usize> {
    assert!(b.len() >= 8 + n * 10, "byte stream quá ngắn");
    let bat_dau = b.len() - 4 - n * 10;
    let khai_bao = u32::from_le_bytes([
        b[bat_dau - 4],
        b[bat_dau - 3],
        b[bat_dau - 2],
        b[bat_dau - 1],
    ]) as usize;
    assert_eq!(khai_bao, n, "n_spans khai báo phải bằng số span dựng");
    (0..n).map(|i| bat_dau + i * 10 + 8).collect()
}

/// Giải mã + xác minh trong `catch_unwind`; trả `(decode_ok, verify_ok)`.
fn decode_verify_khong_panic(b: &[u8]) -> (bool, bool) {
    let m = khong_panic(|| decode(b), "decode panic!").ok();
    let Some(m) = m else {
        return (false, false);
    };
    let hop_le = khong_panic(
        || {
            verify(&m)?;
            for (i, f) in m.funcs.iter().enumerate() {
                let _ = need_stack(&f.code, i as u32)?;
            }
            Ok::<(), VerifyError>(())
        },
        "verify/need_stack panic!",
    )
    .is_ok();
    (true, hop_le)
}

/// LCG tất định — cùng họ với `st309_fuzz_verify.rs`, không phụ thuộc `rand`.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }
    fn duoi(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next() % n as u64) as usize
        }
    }
}

// ---------------------------------------------------------------------------
// (a) `file_id` crafted: mọi giá trị u16 đều phải sống qua encode/decode/verify.
// ---------------------------------------------------------------------------

#[test]
fn file_id_crafted_song_sinh_va_verify_xanh() {
    let cac_ids: &[&[u16]] = &[
        &[0, 0],
        &[0, 1],
        &[1, 2, 3, 4],
        &[0, 0x7FFF, 0x8000, u16::MAX],
        &[u16::MAX; 5],
        &[7, 0, 9, 0, 11, 13],
    ];
    for ids in cac_ids {
        let b = encode(&module_file(ids));
        let m = khong_panic(|| decode(&b), "decode panic trên file_id crafted")
            .expect("decode lỗi trên module hợp lệ");
        let thuc: Vec<u16> = m.funcs[0].spans.iter().map(|s| s.file_id).collect();
        assert_eq!(&thuc, *ids, "file_id phải sống nguyên vẹn qua round-trip");
        khong_panic(|| verify(&m), "verify panic trên file_id crafted")
            .expect("verify phải xanh: file_id chỉ dùng để báo lỗi");
    }
}

#[test]
fn file_id_khac_nhau_trung_byte_span_van_song_sinh() {
    // #99: hai module cùng byte-span nhưng khác file_id ⇒ byte stream phải khác nhau,
    // và decode phải khôi phục đúng hai tệp (không gộp nhầm khi trùng start/end).
    let a = module_file(&[3, 3]);
    let mut bb = a.clone();
    for s in &mut bb.funcs[0].spans {
        s.file_id = 4;
    }
    assert_ne!(encode(&a), encode(&bb), "file_id khác phải đổi byte stream");
    for (m, mong) in [(&a, 3u16), (&bb, 4u16)] {
        let back = decode(&encode(m)).expect("decode");
        assert!(back.funcs[0].spans.iter().all(|s| s.file_id == mong));
    }
}

// ---------------------------------------------------------------------------
// (b) Cắt cụt (truncated) đi ngang qua bảng span / byte file_id — 0 panic.
// ---------------------------------------------------------------------------

#[test]
fn cat_cut_ngang_qua_bang_span_va_file_id_khong_panic() {
    let ids = [0u16, 1, 2, 0x1234, u16::MAX, 9];
    let b = encode(&module_file(&ids));
    let (mut decode_ok, mut verify_ok) = (0u64, 0u64);
    // Mọi độ dài 0..=len, kể cả cắt giữa start/end/file_id của từng span và giữa entry.
    for n in 0..=b.len() {
        let (d, v) = decode_verify_khong_panic(&b[..n]);
        if d {
            decode_ok += 1;
        }
        if v {
            verify_ok += 1;
        }
    }
    assert!(decode_ok > 0, "phải có lát cắt decode được");
    assert!(verify_ok > 0, "phải có lát cắt verify xanh");
    assert!(
        decode_ok < (b.len() + 1) as u64,
        "phải có lát cắt bị từ chối (truncated)"
    );
}

// ---------------------------------------------------------------------------
// (c) Đột biến byte `file_id` + start/end + n_spans — fuzz có đích, 0 panic.
// ---------------------------------------------------------------------------

#[test]
fn file_id_byte_mutate_khong_panic() {
    let ids = [0u16, 1, 0x00FF, 0x1234, u16::MAX];
    let b = encode(&module_file(&ids));
    let vi_tri = vi_tri_file_id(&b, ids.len());
    assert_eq!(vi_tri.len(), ids.len());
    let mut rng = Lcg(0x5C38_6B00_2026_1130);
    let (mut decode_ok, mut verify_ok) = (0u64, 0u64);
    for _ in 0..4_000 {
        let mut dot = b.clone();
        let p = vi_tri[rng.duoi(vi_tri.len())] + rng.duoi(2);
        dot[p] = rng.next() as u8; // đập cả 2 byte của file_id (LE) lẫn lẻ từng byte
        let (d, v) = decode_verify_khong_panic(&dot);
        if d {
            decode_ok += 1;
        }
        if v {
            verify_ok += 1;
        }
    }
    assert!(
        decode_ok > 0,
        "đột biến file_id vẫn phải decode được phần lớn"
    );
    assert!(verify_ok > 0, "file_id lạ không được làm verify đỏ vô cớ");
}

#[test]
fn span_start_end_va_so_luong_crafted_bi_tu_choi() {
    let ids = [0u16, 1, 2];
    let b = encode(&module_file(&ids));
    let vi_tri = vi_tri_file_id(&b, ids.len());
    let bat_dau_span = vi_tri[0] - 8;

    // (1) start = u32::MAX, end = 0, file_id = u16::MAX: dữ liệu "lạ" nhưng hợp lệ về bố cục.
    let mut ext = b.clone();
    ext[bat_dau_span..bat_dau_span + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    ext[bat_dau_span + 4..bat_dau_span + 8].copy_from_slice(&0u32.to_le_bytes());
    ext[vi_tri[0]..vi_tri[0] + 2].copy_from_slice(&u16::MAX.to_le_bytes());
    let m = khong_panic(|| decode(&ext), "decode panic trên span lạ")
        .expect("decode phải OK (mọi độ dài tường minh vẫn đúng)");
    assert_eq!(m.funcs[0].spans[0].start, u32::MAX);
    assert_eq!(m.funcs[0].spans[0].file_id, u16::MAX);
    khong_panic(|| verify(&m), "verify panic trên start/end/file_id lạ")
        .expect("verify không so start/end/file_id");

    // (2) n_spans khai thiếu ⇒ decode OK nhưng verify phải SpanMismatch (không panic).
    // Cắt đúng sau 1 span rồi nối entry hợp lệ để decode không đọc nhầm entry từ span bị bỏ.
    let n_fields = bat_dau_span - 4;
    let mut thieu = b[..bat_dau_span + 10].to_vec();
    thieu[n_fields..n_fields + 4].copy_from_slice(&1u32.to_le_bytes());
    thieu.extend_from_slice(&0u32.to_le_bytes()); // entry = 0
    let m2 = khong_panic(|| decode(&thieu), "decode panic trên n_spans thiếu")
        .expect("decode bỏ phần dư, phải OK");
    match khong_panic(|| verify(&m2), "verify panic trên n_spans thiếu") {
        Err(VerifyError::SpanMismatch { .. }) => {}
        other => panic!("phải SpanMismatch, được {other:?}"),
    }

    // (3) n_spans khai quá lớn ⇒ decode từ chối Truncated/BadLength, không panic.
    let mut lon = b.clone();
    lon[n_fields..n_fields + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    match khong_panic(|| decode(&lon), "decode panic trên n_spans lớn") {
        Err(DecodeError::Truncated(_) | DecodeError::BadLength(..)) => {}
        other => panic!("phải Truncated/BadLength, được {other:?}"),
    }
}
