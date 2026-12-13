// SPDX-License-Identifier: MIT OR Apache-2.0
//! ST-19 — **round-trip** VBC1 trên **toàn bộ** bộ ngữ nghĩa (328 ca, ST-27 +5 `.vish` ngoài) + 30 golden biểu thức.
//!
//! Bất biến mỗi ca:
//! 1. codegen thành công (không `Unsupported`);
//! 2. `module.total_code() > 0` (chống xanh-giả: mỗi tệp **có** lệnh);
//! 3. `decode(encode(m)) == m` (cấu trúc);
//! 4. `encode(decode(encode(m))) == encode(m)` (byte);
//! 5. `m.is_well_formed()` (chỉ số const/hàm hợp lệ, bảng span khớp).

use std::path::{Path, PathBuf};

use vis_bytecode::{compile, decode, encode};

/// **VD-241 Gate 1** — hạ một tệp với `std_mods` quét từ chính nguồn (`use std.<tên>`), đúng
/// cách `vis-cli/src/modules.rs` làm: nhờ vậy test/sem chạy được ca `use std.*` (trước Gate 1
/// không có ca nào). Chỉ nhận module std hợp lệ (`vis_hir::stdlib::module_ho_tro`).
fn pha_std(text: &str) -> Vec<String> {
    let mut ds = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("use ") else {
            continue;
        };
        let mut seg = rest.split('.').map(str::trim);
        if seg.next() != Some("std") {
            continue;
        }
        let m = seg.next().unwrap_or_default();
        if vis_hir::stdlib::module_ho_tro(m) && !ds.contains(&m.to_string()) {
            ds.push(m.to_string());
        }
    }
    ds
}

/// Như [`vis_types::lower`] nhưng nạp `std_mods` quét được (mặc định Permissive giữ nguyên).
fn ha_std(cst: &vis_syntax::Cst, lex: &vis_syntax::LexOutput, text: &str) -> vis_types::HirOutput {
    let opts = vis_types::LowerOptions {
        std_mods: pha_std(text),
        ..vis_types::LowerOptions::default()
    };
    vis_types::lower_with(cst, lex, opts)
}

fn goc() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../")
}

/// Số ca **cố ý lỗi tĩnh** (có `.err`) — không sinh mã.
fn so_ca_loi(ds: &[PathBuf]) -> usize {
    ds.iter()
        .filter(|p| p.with_extension("err").exists())
        .count()
}

fn tep_sem() -> Vec<PathBuf> {
    let dir = goc().join("test/sem");
    let mut out = Vec::new();
    for nhom in std::fs::read_dir(&dir).expect("đọc test/sem") {
        let nhom = nhom.expect("entry").path();
        if !nhom.is_dir() {
            continue;
        }
        for f in std::fs::read_dir(&nhom).expect("đọc nhóm") {
            let p = f.expect("entry").path();
            if p.extension()
                .map(|x| x == "vis" || x == "vish")
                .unwrap_or(false)
            {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

fn bien_dich(p: &Path) -> Result<vis_bytecode::Module, String> {
    let src = std::fs::read_to_string(p).map_err(|e| format!("đọc {}: {e}", p.display()))?;
    let mode = if p.extension().map(|x| x == "vish").unwrap_or(false) {
        vis_syntax::Mode::Command
    } else {
        vis_syntax::Mode::Script
    };
    let parsed = vis_syntax::parse(&src, mode);
    assert!(
        parsed.diagnostics.is_empty(),
        "{}: parse phải sạch: {:?}",
        p.display(),
        parsed
            .diagnostics
            .iter()
            .map(|d| (d.code_str(), d.message.clone()))
            .collect::<Vec<_>>()
    );
    let lexed = vis_syntax::lex(&src, mode);
    let h = ha_std(&parsed.cst, &lexed, &src);
    assert!(
        h.diagnostics.is_empty(),
        "{}: lower phải sạch: {:?}",
        p.display(),
        h.diagnostics
            .iter()
            .map(|d| (d.code.short, d.message.clone()))
            .collect::<Vec<_>>()
    );
    compile(&h.hir, &h.symbols, &src).map_err(|e| format!("{}: {e}", p.display()))
}

#[test]
fn roundtrip_tren_toan_bo_323_ca() {
    let tat_ca = tep_sem();
    // **SỬA KÈM LÝ DO (ST-35)**: +8 ca `generic/*` ⇒ 346 ca (327 `.vis` + 19 `.vish`).
    // **SỬA KÈM LÝ DO (ST-56)**: +6 ca nợ lõi A ⇒ **376 ca** (333 `.vis` + 43 `.vish`).
    // **SỬA KÈM LÝ DO (ST-56b)**: +6 ca phép gán ⇒ **382 ca** (339 `.vis` + 43 `.vish`).
    // **SỬA KÈM LÝ DO (ST-57)**: +6 ca `trait/` ⇒ **388 ca** (345 `.vis` + 43 `.vish`).
    // **SỬA KÈM LÝ DO (ST-59)**: +6 ca `vish/` ⇒ **394 ca** (345 `.vis` + 49 `.vish`).
    // **SỬA KÈM LÝ DO (ST-60)**: +22 ca `async/` ⇒ **416 ca** (367 `.vis` + 49 `.vish`).
    // **SỬA KÈM LÝ DO (ST-72)**: +6 ca `cap/` ⇒ 447 ca (397 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R9, VD-178)**: +1 ca `loi/range-khong-int` ⇒ 448 ca (398 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R6, VD-178)**: +4 ca `chuoi/` ⇒ 452 ca (402 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R17, VD-178)**: +`dieu-khien/is-empty` ⇒ 453 ca (403 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R3b, VD-178)**: +`result/let-else` ⇒ 454 ca (404 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R3a, VD-178)**: +`result/if-let-pattern` ⇒ 455 ca (405 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R16, VD-178)**: +`pham-vi/che-ten-let` ⇒ 456 ca (406 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R12a, VD-178)**: +`kieu/type-alias-newtype` ⇒ 457 ca (407 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R11, VD-178)**: +`enum/vi-tri-va-dung-ten` ⇒ 458 ca (408 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R7, VD-178)**: +`so-hoc/chia-nguyen` ⇒ 459 ca (409 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R8, VD-178)**: +`list/chi-so-an-toan` ⇒ 460 ca (410 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R5a, VD-178)**: +`ham/goi-ten` ⇒ 461 ca (411 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R5c, VD-178)**: +`chuoi-phuong-thuc/std-method` ⇒ 462 ca (412 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R20a, VD-178)**: +`assert/thong-diep` ⇒ 463 ca (413 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R20b, VD-178)**: +`list/duyet-nang-cao` ⇒ 464 ca (414 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R19b, VD-178)**: +`loi/doi-dau-tran` (VS0507) ⇒ 465 ca (415 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (R2, VD-178)**: +`optional/{int-qhap-gan, map-get-lot, t-qhap-generic}` +
    //   `loi/none-bo` (VS0203) ⇒ **469 ca** (419 .vis + 50 .vish).
    // **SỬA KÈM LÝ DO (VD-240-b, 2026-11-19)**: +4 grid ⇒ **473 ca** (423 `.vis` + 50 `.vish`).
    // **SỬA KÈM LÝ DO (VD-241 §3, 2026-11-19)**: +10 ca `optional/long-*` + `ban-ghi/field-optional`
    //   (9 `.vis`/`.err` khoá Option lồng thật) ⇒ **483 ca** (433 `.vis` + 50 `.vish`).
    // **SỬA KÈM LÝ DO (VD-241 §7, 2026-11-19)**: +3 ca `optional/` (`none-three-states`,
    //   `long-none-param`, `long-none-return`); đổi `long-reject-e` (`.err`) → `long-none-e` hợp lệ
    //   ⇒ **486 ca** (436 `.vis` + 50 `.vish`, **88 `.err`**).
    // **SỬA KÈM LÝ DO (VD-241 đợt coercion, 2026-11-19)**: +1 xanh `optional/long-option-matrix.vis`
    //   ⇒ **487 ca** (437 `.vis` + 50 `.vish`, **88 `.err`**).
    // **SỬA KÈM LÝ DO (VD-241 Gate 1, 2026-11-19)**: 487 → **514** (+27 ca `sqlite/`: 464 `.vis` + 50 `.vish`, 96 `.err`).
    // **SỬA KÈM LÝ DO (VD-241 pre-merge, 2026-11-19)**: 514 → **525** (+11 ca `sqlite/`; 8 `.err` → `.out`).
    // **SỬA KÈM LÝ DO (dynlit VD-241, 2026-12-11)**: +1 ca hợp lệ `field-optional-dung`;
    // hai ca cũ thành `.err` ⇒ **526** (**476** `.vis` + 50 `.vish`).
    // **SỬA KÈM LÝ DO (#222, VD-597 Q6, ST-514g)**: +6 ca `match` trên subject `{error}` (5 `generic/` +
    // 1 `loi/`; 3 `.err` `VS0402` + 3 `.out`) ⇒ **532** (**482** `.vis` + 50 `.vish`, **93** `.err`).
    // **SỬA KÈM LÝ DO (#223, VD-597 Q6, ST-514i)**: +5 fixture `generic/prov-*` (3 `.out` + 2 `.err`) ⇒ **537** (**487** `.vis` + 50 `.vish`, **94** `.err`).
    // **SỬA KÈM LÝ DO (lambda-expect, VD-597 Q7, ST-514j)**: +12 ca `ham/`+`list/` lambda-expect (8 `.err` + 4 `.out`) ⇒ **549** (**499** `.vis` + 50 `.vish`, **102** `.err`).
    // **SỬA KÈM LÝ DO (ST-515 lát E, VD-602)**: `prov-list-t-tra-list-int` sang `.err` ⇒ 103 `.err`.
    // **SỬA KÈM LÝ DO (ST-783)**: +1 ca `ham/show-va-noi-suy` ⇒ 550 ca (500 `.vis` + 50 `.vish`).
    // **SỬA KÈM LÝ DO (ST-803)**: +2 ca range `match-nang-cao/range-{kieu,mo}` ⇒ **552 ca**
    // (502 `.vis` + 50 `.vish`).
    // **SỬA KÈM LÝ DO (ST-811)**: +2 ca `list/{sum-float-rong,push-k3-cau-lenh}` ⇒ **554 ca**
    // (504 `.vis` + 50 `.vish`).
    assert_eq!(tat_ca.len(), 558, "phải đủ 558 ca (508 .vis + 50 .vish)");
    // Ca **cố ý lỗi tĩnh** (có `.err`) không sinh mã — `sem.rs` kiểm chúng bằng chẩn đoán.
    let so_loi = so_ca_loi(&tat_ca);
    let ds: Vec<PathBuf> = tat_ca
        .iter()
        .filter(|p| !p.with_extension("err").exists())
        .cloned()
        .collect();
    assert_eq!(ds.len() + so_loi, 558);
    let mut loi = Vec::new();
    let mut tong_lenh = 0usize;
    for p in &ds {
        match bien_dich(p) {
            Err(e) => loi.push(e),
            Ok(m) => {
                assert!(
                    m.total_code() > 0,
                    "{}: module rỗng (chống xanh-giả)",
                    p.display()
                );
                tong_lenh += m.total_code();
                assert!(m.is_well_formed(), "{}: module không hợp lệ", p.display());
                let bytes = encode(&m);
                let m2 = decode(&bytes).unwrap_or_else(|e| panic!("{}: decode: {e}", p.display()));
                assert_eq!(m2, m, "{}: decode(encode) ≠ module", p.display());
                assert_eq!(
                    encode(&m2),
                    bytes,
                    "{}: encode(decode(encode)) ≠ encode",
                    p.display()
                );
            }
        }
    }
    assert!(loi.is_empty(), "ca không biên dịch được: {loi:#?}");
    assert!(
        tong_lenh > 278,
        "tổng số lệnh phải > số ca, thật {tong_lennh}",
        tong_lennh = tong_lenh
    );
}

#[test]
fn roundtrip_30_golden_bieu_thuc() {
    let p = goc().join("test/expr/golden.expr");
    let text = std::fs::read_to_string(&p).expect("đọc golden.expr");
    // Chỉ ca **hợp lệ** (vế phải là sexp `(`); các ca cố ý lỗi (`!VS…`, `paren`) không sinh mã.
    let dong: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim_start().starts_with("//") && !l.trim().is_empty())
        .filter(|l| {
            let rhs = l.split(" => ").nth(1).unwrap_or("");
            rhs.starts_with('(')
        })
        .collect();
    assert!(dong.len() >= 20, "đọc được {} golden hợp lệ", dong.len());
    let mut ok = 0;
    for (i, l) in dong.iter().enumerate() {
        let expr = l.split(" => ").next().expect("có `=>`");
        let src = format!("print({expr})\n");
        let parsed = vis_syntax::parse(&src, vis_syntax::Mode::Script);
        assert!(
            parsed.diagnostics.is_empty(),
            "golden #{i} `{expr}`: {:?}",
            parsed
                .diagnostics
                .iter()
                .map(|d| d.message.clone())
                .collect::<Vec<_>>()
        );
        let lexed = vis_syntax::lex(&src, vis_syntax::Mode::Script);
        let h = ha_std(&parsed.cst, &lexed, &src);
        let m = compile(&h.hir, &h.symbols, &src)
            .unwrap_or_else(|e| panic!("golden #{i} `{expr}`: {e}"));
        assert!(m.total_code() > 0);
        let bytes = encode(&m);
        assert_eq!(decode(&bytes).expect("decode"), m);
        ok += 1;
    }
    assert_eq!(ok, dong.len());
}

#[test]
fn code_len_khong_rong_va_co_span() {
    let ds = tep_sem();
    for p in ds.iter().take(10) {
        let m = bien_dich(p).unwrap_or_else(|e| panic!("{e}"));
        for f in &m.funcs {
            assert!(!f.code.is_empty(), "{}: hàm `{}` rỗng", p.display(), f.name);
            assert_eq!(f.code.len(), f.spans.len(), "bảng span phải khớp code");
            assert!(f.max_stack >= 1, "max_stack phải ≥ 1");
        }
    }
}

/// **ST-367a (VD-396, #99)** — `Span.file_id` là một phần của bố cục artifact: phải sống qua
/// `encode`/`decode` và **khác biệt** giữa tệp chính (`0`) với module (`1`), ngay cả khi hai span
/// có cùng byte-span (tình huống gây ra báo sai tệp ở #99).
#[test]
fn span_file_id_song_sinh_qua_encode_decode() {
    use vis_bytecode::encode::span_file;
    use vis_bytecode::{Const, Func, Instr, Module, HASH_LEN, VERSION};

    let m = Module {
        version: VERSION,
        source_hash: [3u8; HASH_LEN],
        consts: vec![Const {
            kind: 0,
            text: "1".into(),
        }],
        funcs: vec![Func {
            name: "main".into(),
            arity: 0,
            nparams: 0,
            nlocals: 1,
            max_stack: 2,
            code: vec![Instr::Const(0), Instr::Return],
            // Cùng byte-span nhưng khác tệp — encoded phải giữ nguyên hai `file_id`.
            spans: vec![span_file(0, 4, 5), span_file(1, 4, 5)],
        }],
        entry: 0,
    };
    let bytes = encode(&m);
    let back = decode(&bytes).expect("decode artifact có file_id");
    assert_eq!(back, m);
    assert_eq!(
        back.funcs[0]
            .spans
            .iter()
            .map(|s| s.file_id)
            .collect::<Vec<_>>(),
        vec![0, 1],
        "file_id phải sống qua round-trip"
    );
    // Bố cục mới: mỗi span = start u32 + end u32 + file_id u16 = 10 byte (trước đây 8).
    let tail = &bytes[bytes.len() - 24..bytes.len() - 4]; // 2 span, bỏ 4 byte `entry`
    assert_eq!(
        tail,
        &[
            4, 0, 0, 0, 5, 0, 0, 0, 0, 0, // span 0: tệp chính
            4, 0, 0, 0, 5, 0, 0, 0, 1, 0, // span 1: module, cùng byte-span
        ]
    );
}

/// **ST-803** — sentinel đầu mút mở `18..` (`u32::MAX`) phải qua được `encode`/`decode`:
/// decode từng chối nhầm sentinel là chỉ số const ngoài phạm vi, làm roundtrip fixture
/// `match-nang-cao/range-mo.vis` đỏ dù `vis run` vẫn chạy.
#[test]
fn range_mo_sentinel_qua_encode_decode() {
    let d = std::env::temp_dir().join(format!("vis-vbc-range-mo-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    let f = d.join("r.vis");
    std::fs::write(
        &f,
        "match 20:\n    18..: print(\"cao\")\n    _: print(\"thap\")\n",
    )
    .expect("ghi tệp");
    let m = bien_dich(&f).expect("compile range mở");
    let bytes = encode(&m);
    let m2 = decode(&bytes).expect("decode range mở");
    assert_eq!(m2, m, "decode(encode) ≠ module");
    assert!(m.is_well_formed(), "module phải well-formed");
    let _ = std::fs::remove_dir_all(&d);
}
