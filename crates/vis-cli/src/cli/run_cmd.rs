// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-300b (VD-283)** — lệnh `vis run` và host FS của nó, tách khỏi `main.rs` (R1).

use crate::cli::run::{
    ap_ngan_sach, doc_gioi_han, doc_stdin, in_sandbox_check, in_thoi_gian, ma_thoat_khi_loi,
    run_dry, usage_run, NganSach,
};
use crate::*;
use vis_cli::net::Net as HostNet;

mod host_fs;
use host_fs::HostFs;
use vis_host_native::env::EnvHostNative;
use vis_host_native::io::IoHostNative;
use vis_host_native::rand::RandHostNative;

mod ho_tro;
use ho_tro::do_luong_chay;
pub(crate) use ho_tro::{
    dong_chan_doan, hir_can_frame, kiem_cu_phap_probe, vi_tri_runtime, xuat_stdout,
};

/// `vis run [--tap] [--stdin] <tệp.vis> [-- args…]` — parse → lower → check → **VM (mặc định)** hoặc interp (`--interp`) (ST-14, ST-425).
/// **VD-270**: `--stdin` thay tệp bằng bộ đệm UTF-8, tên ảo `-`, luôn **script mode**.
pub(crate) fn run_run(rest: &[String]) -> ExitCode {
    let mut tap = false;
    let mut dung_vm = true;
    // **ST-292 (P4)**: số worker evaluator; mặc định 1 = đường cũ, không đổi default.
    let mut workers = 1usize;
    let mut da_dat_workers = false;
    let mut dump = false;
    let mut dung_cache = true;
    let mut dump_deps = false;
    // **ST-72 (VD-106 (2))**: in quyền khai báo của `main` rồi exit 0, **không** chạy.
    let mut dry = false;
    // **ST-73 (VD-107)**: probe Landlock (chỉ đọc) + mức cưỡng chế runtime; **không** chạy chương trình.
    let mut sandbox_check = false;
    // **ST-132 (VD-120)**: cưỡng chế **thật** bằng kernel (Landlock) khi chạy — opt-in, chỉ Linux.
    let mut sandbox = false;
    // **ST-72b (VD-103)**: `--grant <tên>=<path>` thay root của cap đã khai (không thêm quyền mới).
    let mut grants: Vec<(String, String)> = Vec::new();
    let mut explain_perms = false;
    // **VD-241 pre-merge §8 (2026-11-19)**: opt-in thông điệp thô từ SQLite (có thể chứa SQL
    // fragment/bound values); mặc định mọi thông điệp từ SQLite chỉ gồm mã lỗi + tên lớp + offset.
    let mut sqlite_debug = false;
    // **ST-81 (VD-108)**: mọi truy cập fs/net phải nằm trong `cap` đã khai (mặc định: không siết).
    let mut strict_caps = false;
    // **ST-130 (VD-124)**: thoát **tường minh** khỏi chế độ siết mặc định khi chương trình dùng gói
    // (`use pkg.*`) — khi đó in **một** dòng cảnh báo ra stderr.
    let mut no_strict_caps = false;
    // **ST-395b (Sóng 84)**: `--audit-caps` — chỉ ghi nhận thiếu quyền, không chặn.
    let mut audit_caps = false;
    // `vis run --no-extern`: tắt chương trình ngoài (lệnh lạ ⇒ `VS0601`).
    let mut co_no_extern = false;
    // **VD-270**: nguồn chương trình là **stdin** (tệp ảo `-`), không phải đường tệp.
    let mut stdin_ra = false;
    // **ST-426 (VD-507)**: `-e '<mã>'` — chạy một đoạn mã như tệp ảo `-` (như `--stdin`).
    let mut ma_nguon: Option<String> = None;
    // **VD-270**: `--time` — in một dòng đồng hồ tường quanh **đúng lời gọi runtime** ra stderr.
    let mut do_thoi_gian = false;
    // **ST-290 (VD-273)**: ngân sách thực thi ngữ nghĩa — mặc định 40M, đổi bằng một trong hai cờ.
    let mut ngan_sach = NganSach::MacDinh;
    let mut da_chon_budget = false;
    let mut tep: Option<String> = None;
    // **ST-711 (VD-762)**: chỉ số token tệp trong `rest` — cần khi chạy lại gói `.visb`.
    let mut tep_i: Option<usize> = None;
    let mut prog_args: Vec<String> = Vec::new();
    let mut mock_tep: Option<String> = None;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--tap" => tap = true,
            // **ST-425 (VD-507)**: VM là **mặc định**; `--vm` giữ để tương thích script cũ.
            // `--interp` chọn engine thông dịch HIR (tham chiếu/debug) — cùng ngữ nghĩa.
            "--vm" => dung_vm = true,
            "--interp" => dung_vm = false,
            // **ST-292 (P4)**: `--workers <N>` — N=1 giữ đường cũ; N=0/không phải số ⇒ lỗi dùng.
            "--workers" => {
                i += 1;
                let Some(v) = rest.get(i) else {
                    eprintln!("vis run: `--workers` cần số nguyên >= 1");
                    return ExitCode::from(2);
                };
                match v.parse::<usize>() {
                    Ok(0) => {
                        eprintln!("vis run: `--workers 0` không hợp lệ (phải >= 1)");
                        return ExitCode::from(2);
                    }
                    Ok(n) => {
                        workers = n;
                        da_dat_workers = true;
                    }
                    Err(_) => {
                        eprintln!("vis run: `--workers {v}` phải là số nguyên >= 1");
                        return ExitCode::from(2);
                    }
                }
            }
            "--dump-bytecode" => dump = true,
            // ST-23: cache bytecode bật **mặc định** cho đường VM; `--no-cache` để tắt.
            "--no-cache" => dung_cache = false,
            // ST-25: in cây phụ thuộc của module.
            "--dump-deps" => dump_deps = true,
            "--dry" => dry = true,
            "--strict-caps" => strict_caps = true,
            "--no-strict-caps" => no_strict_caps = true,
            "--audit-caps" => audit_caps = true,
            "--sandbox-check" => sandbox_check = true,
            "--sandbox" => sandbox = true,
            "--grant" => {
                i += 1;
                let Some(v) = rest.get(i) else {
                    eprintln!("vis run: `--grant` cần giá trị dạng <tên>=<đường-dẫn>");
                    return ExitCode::from(2);
                };
                let Some((ten, duong)) = v.split_once('=') else {
                    eprintln!("vis run: `--grant {v}` phải dạng <tên>=<đường-dẫn>");
                    return ExitCode::from(2);
                };
                grants.push((ten.to_string(), duong.to_string()));
            }
            // ST-27: in nhật ký quyền trước mỗi lần chạy chương trình ngoài.
            "--explain-perms" => explain_perms = true,
            // VD-241 pre-merge §8: thông điệp thô từ SQLite (chỉ khi user chủ động bật).
            "--sqlite-debug" => sqlite_debug = true,
            // ST-27: tắt chương trình ngoài ⇒ lệnh lạ `VS0601`.
            "--no-extern" => co_no_extern = true,
            // **VD-270**: đọc chương trình từ stdin (tệp ảo `-`).
            "--stdin" => stdin_ra = true,
            // **ST-426 (VD-507)**: `vis run -e '<mã>'` — chạy một dòng, không cần tệp.
            "-e" => {
                i += 1;
                let Some(code) = rest.get(i) else {
                    eprintln!("vis run: `-e` cần mã nguồn sau nó");
                    return ExitCode::from(2);
                };
                if ma_nguon.is_some() {
                    eprintln!("vis run: chỉ nhận một `-e`");
                    return ExitCode::from(2);
                }
                ma_nguon = Some(code.clone());
            }
            // **VD-270**: đo đồng hồ tường quanh lời gọi runtime (xem `usage_run`/`in_thoi_gian`).
            "--time" => do_thoi_gian = true,
            // **ST-290 (VD-273)**: ngân sách ngữ nghĩa của lần chạy.
            "--max-budget" => {
                if da_chon_budget {
                    eprintln!("vis run: chỉ nhận **một** cờ ngân sách");
                    return ExitCode::from(2);
                }
                i += 1;
                let Some(v) = rest.get(i) else {
                    eprintln!("vis run: `--max-budget` cần số nguyên dương");
                    return ExitCode::from(2);
                };
                match doc_gioi_han(v) {
                    Ok(n) => ngan_sach = NganSach::GioiHan(n),
                    Err(e) => {
                        eprintln!("vis run: {e}");
                        return ExitCode::from(2);
                    }
                }
                da_chon_budget = true;
            }
            "--unlimited-budget" => {
                if da_chon_budget {
                    eprintln!("vis run: chỉ nhận **một** cờ ngân sách");
                    return ExitCode::from(2);
                }
                ngan_sach = NganSach::KhongGioiHan;
                da_chon_budget = true;
            }
            // ST-42: `FsHost` **mock tất định** từ kịch bản JSON (test hermetic).
            "--fs-mock" => {
                if i + 1 >= rest.len() {
                    eprintln!("vis run: `--fs-mock` cần đường dẫn tệp kịch bản");
                    return ExitCode::from(2);
                }
                i += 1;
                mock_tep = Some(rest[i].clone());
            }
            "--" => {
                prog_args = rest[i + 1..].to_vec();
                break;
            }
            a if a.starts_with('-') => {
                eprintln!("vis run: không hỗ trợ cờ `{a}`");
                return ExitCode::from(2);
            }
            a => {
                if tep.is_some() {
                    eprintln!("vis run: chỉ nhận **một** tệp");
                    return ExitCode::from(2);
                }
                tep = Some(a.to_string());
                tep_i = Some(i);
            }
        }
        i += 1;
    }
    // **VD-270/ST-426**: `--stdin`/`-e` là nguồn chương trình **riêng** — không lẫn với tệp.
    let nguon_chuoi = stdin_ra || ma_nguon.is_some();
    if stdin_ra && ma_nguon.is_some() {
        eprintln!("vis run: `--stdin` không đi với `-e`");
        return usage_run();
    }
    if nguon_chuoi {
        if let Some(t) = &tep {
            eprintln!("vis run: `--stdin` không đi với tệp `{t}` (chỉ một nguồn chương trình)");
            return usage_run();
        }
        // Ba cờ chỉ có nghĩa với **đường dẫn tệp**; stdin không có tên ổn định để in/nạp lại.
        for (bat, ten) in [
            (dump, "--dump-bytecode"),
            (dump_deps, "--dump-deps"),
            (dry, "--dry"),
        ] {
            if bat {
                eprintln!("vis run: không hỗ trợ `{ten}` khi dùng --stdin");
                return usage_run();
            }
        }
    }
    let tep = match tep {
        Some(t) => t,
        None if nguon_chuoi => "-".to_string(),
        None => return usage_run(),
    };
    // **ST-711 (VD-762)**: gói `.visb` ⇒ giải nén ra thư mục tạm rồi chạy lại chính binary này
    // với **nguyên** `rest` (thay token tệp gói bằng tệp chính đã giải nén) — giữ cwd/stdio/mọi cờ.
    if tep.ends_with(".visb") {
        return crate::cli::bundle::chay_goi(&tep, rest, tep_i.unwrap_or(0));
    }
    // ST-411b (VD-479): VIS_WORKERS (chỉ khi chưa đặt --workers).
    if !da_dat_workers {
        if let Ok(v) = std::env::var("VIS_WORKERS") {
            let v = v.trim();
            if !v.is_empty() {
                if v.eq_ignore_ascii_case("auto") {
                    workers = std::thread::available_parallelism()
                        .map(|n| n.get().clamp(1, 16))
                        .unwrap_or(1);
                } else {
                    match v.parse::<usize>() {
                        Ok(0) => {
                            eprintln!(
                                "vis run: `VIS_WORKERS=0` không hợp lệ (phải >= 1 hoặc auto)"
                            );
                            return ExitCode::from(2);
                        }
                        Ok(n) => workers = n,
                        Err(_) => {
                            eprintln!(
                                "vis run: `VIS_WORKERS={v}` phải là số nguyên >= 1 hoặc auto"
                            );
                            return ExitCode::from(2);
                        }
                    }
                }
            }
        }
    }
    // **ST-130 (VD-124)**: hai cờ mâu thuẫn nhau ⇒ lỗi rõ, không đoán ý người dùng.
    if strict_caps && no_strict_caps {
        eprintln!("vis run: `--strict-caps` và `--no-strict-caps` mâu thuẫn nhau");
        return ExitCode::from(2);
    }
    if audit_caps && strict_caps {
        eprintln!("vis run: `--audit-caps` và `--strict-caps` mâu thuẫn nhau");
        return ExitCode::from(2);
    }
    // **ST-290 (VD-273)**: áp ngân sách phiên **một lần** cho cả interp lẫn VM.
    ap_ngan_sach(ngan_sach);
    // **ST-292 (P4)**: N>1 nối **cùng** giới hạn phiên vào `SharedBudget` của pool;
    // `--unlimited-budget` ⇒ `None` (không charge). N=1 không tạo budget (đường cũ).
    let worker_budget = if workers > 1 {
        vis_runtime::rt::fee::gioi_han_phien()
            .map(|n| std::sync::Arc::new(vis_runtime::rt::fee::SharedBudget::new(n, 256)))
    } else {
        None
    };
    // ST-18: `.vish` chạy được (parse → `cmd_lower` → tyck → interp), không còn `Bail out!`.
    let fs_mock: Option<fsmock::FsMock> = match &mock_tep {
        None => None,
        Some(p) => match std::fs::read_to_string(p) {
            Ok(s) => match fsmock::FsMock::tu_json(&s) {
                Ok(m) => Some(m),
                Err(e) => {
                    eprintln!("vis run: {e}");
                    return ExitCode::from(2);
                }
            },
            Err(e) => {
                eprintln!("vis run: không đọc được kịch bản `--fs-mock` `{p}`: {e}");
                return ExitCode::from(2);
            }
        },
    };
    // **VD-270**: stdin luôn **script mode** (tên ảo `-` không có đuôi `.vish`); đường tệp giữ
    // nguyên luật chọn chế độ theo đuôi.
    let che_do = if !nguon_chuoi && tep.ends_with(".vish") {
        vis_syntax::Mode::Command
    } else {
        vis_syntax::Mode::Script
    };
    let text = if let Some(c) = &ma_nguon {
        c.clone()
    } else if stdin_ra {
        match doc_stdin() {
            Ok(t) => t,
            Err(ma) => return ma,
        }
    } else {
        match std::fs::read_to_string(&tep) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("vis run: không đọc được `{tep}`: {e}");
                return ExitCode::from(2);
            }
        }
    };
    // **ST-73 (VD-107)**: `--sandbox-check` — probe Landlock **chỉ đọc** + mức cưỡng chế runtime;
    // in **stdout**, exit 0/3/4, **không** chạy chương trình.
    if sandbox_check {
        if let Some(ma) = kiem_cu_phap_probe(&tep, &text, che_do) {
            return ma;
        }
        let caps = quyen::ds_cap(&text, che_do);
        return in_sandbox_check(&caps, strict_caps, no_strict_caps);
    }
    // **ST-72 (VD-106 (2))**: `--dry` — chỉ in quyền từ CST của `main`, exit 0, **không** chạy.
    if dry {
        if let Some(ma) = kiem_cu_phap_probe(&tep, &text, che_do) {
            return ma;
        }
        return run_dry(&tep, &text, che_do, strict_caps, no_strict_caps);
    }
    // **ST-72b (VD-103/VD-106)**: quyền theo `cap` của `main` + `--grant`.
    // **ST-130 (VD-124)**: khối `quyen::tao` **dời xuống sau** `modules::load_with` — chế độ siết mặc
    // định phụ thuộc **đồ thị import** (có `pkg.*` hay không).
    let ds_cap = quyen::ds_cap(&text, che_do);
    let goc = std::env::current_dir().unwrap_or_default();
    if tap {
        eprintln!("TAP version 13");
        eprintln!("1..1");
    }
    // **ST-87b (VD-109)**: **BỎ fast-path cache một tệp** — nó đọc khoá v1 (`cache::khoa`, không có
    // `rel`/deps) trong khi mọi chỗ ghi dùng khoá v2 (`cache::khoa_multi`) ⇒ **hit = 0 lần**, chỉ là
    // nhánh chết. Đường duy nhất: nạp module → frontend → `khoa_multi` (cache hit bỏ codegen). Đo:
    // tệp nhỏ lần 2 **~12 ms** (frontend ~1 ms), không hồi quy.
    // 1–3) nạp **module** (ST-25): đa tệp, `use`, cấm vòng, chẩn đoán đúng tên tệp.
    let nap = if nguon_chuoi {
        // **VD-270**: cùng pipeline tệp (lex → parse → hạ → tyck) với tệp chính ảo `-`.
        modules::load_full_stdin(&text, !co_no_extern, true)
    } else {
        modules::load_with(&tep, !co_no_extern)
    };
    let loaded = match nap {
        Ok(l) => l,
        Err(e) => {
            eprintln!("vis run: {e}");
            return ExitCode::from(2);
        }
    };
    // **VD-270**: stdin không có khoá nguồn ổn định và **không** được ghi/đọc cache ⇒ hành vi
    // như `--no-cache` (áp trước cả nhánh `--vm`).
    if nguon_chuoi {
        dung_cache = false;
    }
    if dump_deps {
        eprint!("{}", modules::dump_deps(&loaded));
    }
    // **VD-216 (VD-212, 2026-11-18)**: `VS0111` chết — bỏ bộ lọc chết. Mọi `Severity::Warning`
    // khác (`VS0208`, …) **in** nhưng **không** làm đỏ; `VS0107` (tab) vẫn đỏ (VD-12).
    let mem = |d: &(String, vis_syntax::Diagnostic)| {
        d.1.code.severity == vis_diag::Severity::Warning && d.1.code.short != "VS0107"
    };
    let loi: Vec<&(String, vis_syntax::Diagnostic)> =
        loaded.diags.iter().filter(|x| !mem(x)).collect();
    if !loaded.diags.is_empty() {
        for (rel, d) in &loaded.diags {
            let nhan = if d.code.severity == vis_diag::Severity::Warning && d.code.short != "VS0107"
            {
                "warning"
            } else {
                "error"
            };
            eprintln!(
                "{rel}:{}:{}: {nhan} {}: {}",
                d.line, d.col, d.code.short, d.message
            );
        }
        if !loi.is_empty() {
            if tap {
                let ma = loi.first().map(|(_, d)| d.code.short).unwrap_or("VS0201");
                eprintln!("not ok 1 - {} ({ma})", crate::cli::bundle::ten_hien(&tep));
            }
            return ExitCode::from(2);
        }
    }
    // **ST-409e (`ADR-014` #33)** — `--strict-caps` **mặc định toàn cục** trên `track/v2.0`:
    // `vis run` từ chối quyền ngầm trừ khi khai `--cap …`; `--no-strict-caps` là **cờ thoát hiểm
    // alpha** (chỉ in cảnh báo khi chương trình **dùng gói**, để stderr của script độc lập sạch).
    let co_pkg = loaded.files.iter().any(|f| f.rel.starts_with("pkg/"));
    // **ST-409e/L1 (`ADR-014` #33)**: `--audit-caps` hàm ý **không chặn** ("ghi nhận mà không
    // chặn thực thi"), nên nó tự tắt cưỡng chế — mâu thuẫn **chỉ** khi người dùng truyền
    // `--strict-caps` tường minh (bắt ở nhánh kiểm cờ phía trên).
    let siet = !no_strict_caps && !audit_caps;
    if co_pkg && no_strict_caps && !strict_caps {
        eprintln!(
            "vis run: cảnh báo: chương trình dùng gói nhưng chạy với `--no-strict-caps` — KHÔNG siết quyền (VD-124)"
        );
    }
    let mut quyen = match quyen::tao(&ds_cap, &grants, &goc, siet) {
        Ok(q) => q,
        Err(e) => {
            eprintln!("vis run: {e}");
            return ExitCode::from(2);
        }
    };
    quyen.dat_audit(audit_caps);
    // ST-240 (#177): giữ bảng `file_id → rel` trước khi partial-move `loaded` vào `h`.
    let file_rel = loaded.file_rel.clone();
    // **B′**: giữ bảng ghi ngược literal→đích từ tyck cho cả hai engine.
    let rec_ghi = loaded.rec_ghi.clone();
    let mut h = vis_types::HirOutput {
        hir: loaded.hir,
        diagnostics: Vec::new(),
        symbols: loaded.symbols,
        types: loaded.types,
        error: None,
    };
    // **ST-93 (VD-111)**: trong `.vish`, **pipeline cấp tệp** là chương trình; `fn main` (nếu có)
    // chỉ **khai `cap`** — không được "nuốt" pipeline. Chỉ bỏ `main` khi có **cả** câu lệnh cấp tệp;
    // `.vish` chỉ có `main` vẫn chạy `main` như cũ. Cả interp + VM nhận **cùng** HIR đã lọc.
    if che_do == vis_syntax::Mode::Command
        && !h.hir.stmts.is_empty()
        && h.hir
            .items
            .iter()
            .any(|it| matches!(it, vis_hir::HItem::Fn(f) if f.name == "main"))
    {
        h.hir
            .items
            .retain(|it| !matches!(it, vis_hir::HItem::Fn(f) if f.name == "main"));
    }
    // ST-54: chẩn đoán front end (parse/hạ/tyck) cho **cửa codegen** — defense-in-depth.
    let chan_doan: Vec<vis_syntax::Diagnostic> =
        loaded.diags.iter().map(|(_, d)| d.clone()).collect();
    // **ST-132 (VD-120)**: `--sandbox` — áp ruleset Landlock lên luồng này (luồng chạy kế tiếp thừa
    // hưởng) **sau** khi đã nạp xong chương trình/module, **trước** khi chạy. Tắt cache: trong
    // domain, ghi/đọc thư mục cache nằm ngoài `cap` ⇒ luôn trượt, bật chỉ tổ nhiễu.
    if sandbox {
        if let Err(ma) = cli::run::ap_sandbox(&quyen) {
            return ma;
        }
        dung_cache = false;
    }
    // 4) chạy — **trong luồng có stack lớn** (ST-15): đệ quy sâu (đến cap `MAX_CALL_DEPTH` = 10^4)
    //    không được làm tràn stack process; cap vượt ⇒ `VS0501` bình thường.
    // **ST-56b (VD-97 (5))**: phần tử thứ 4 = **lỗi codegen** (đường `--vm`) ⇒ exit ≠ 0.
    // **VD-241 §3/T5 (A0, 2026-11-19)**: phần tử thứ 5 = `exit_val` từ `RunOutput` (Err ⇒ 1).
    // **VD-270**: phần tử thứ 6 = số **micro-giây** quanh lời gọi runtime (`None` nếu không xin
    // `--time`, hoặc runtime chưa từng chạy vì codegen lỗi).
    let la_async = hir_can_frame(&h.hir);
    let (stdout, diags, steps, loi_codegen, exit_val, thoi_gian_us) = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("vis-run".into())
            // 256 MiB: đo được ~8 KiB/khung ⇒ 10^4 khung ≈ 80 MiB, còn dư.
            .stack_size(256 * 1024 * 1024)
            .spawn_scoped(scope, || {
                // ST-33/ST-63/VD-241: `std.fs`/`std.net`/`std.sqlite` đi qua host (chỉ CLI biết OS).
                // **ST-89 (VD-110)**: `.vish` (trừ `--no-extern`) truyền **cùng** runner Ngoai mà
                // interp dùng — VM chỉ gọi qua trait, không chạm OS.
                let mut runner = ngoai::Runner {
                    giai_thich: explain_perms,
                    cho_phep_proc: quyen.cho_phep_proc(),
                    audit_proc: quyen.audit_proc(),
                    allow_proc: quyen.allow_proc(),
                    ..ngoai::Runner::default()
                };
                // **Sóng 126 (VD-523)**: `std.proc` dùng chung runner Ngoai ở **mọi chế độ**
                // (trước đây chỉ Command mode cho `exec.*`); `--no-extern` vẫn tắt hết, và
                // `cap[Proc]`/strict-caps vẫn cưỡng chế như cũ.
                let co_ngoai = !co_no_extern;
                let mut fs_tho = HostFs::tao(explain_perms, fs_mock.as_ref());
                let mut net_tho = HostNet::moi(explain_perms);
                let mut db_tho = db::Db::moi(explain_perms);
                db_tho.dat_sqlite_debug(sqlite_debug);
                let mut fs = quyen::FsGuard {
                    trong: &mut fs_tho,
                    quyen: &quyen,
                };
                let mut net = quyen::NetGuard {
                    trong: &mut net_tho,
                    quyen: &quyen,
                };
                let mut dbg = db::DbGuard {
                    trong: &mut db_tho,
                    quyen: &quyen,
                };
                // **Sóng 118 (VD-515)**: host môi trường + stderr/tty native.
                let mut env_tho = EnvHostNative;
                let mut io_tho = IoHostNative;
                let mut rand_tho = RandHostNative::new();
                #[cfg(any(unix, windows))]
                let async_rc = match vis_cli::async_net::AsyncNet::try_new(explain_perms) {
                    Ok(n) => std::rc::Rc::new(std::cell::RefCell::new(n)),
                    Err(e) => {
                        eprintln!("vis: không khởi tạo được mạng async: {e}");
                        // Closure scoped trả tuple; `loi_codegen=true` ⇒ CLI exit 1 (không 101).
                        return (String::new(), Vec::new(), 0, true, 1, None);
                    }
                };
                #[cfg(any(unix, windows))]
                let mut async_host = vis_cli::async_net::AsyncNetHost {
                    inner: async_rc.clone(),
                    cookie: vis_core::cookie::CookieJar::new(),
                };
                #[cfg(any(unix, windows))]
                let mut async_guard = quyen::NetGuard {
                    trong: &mut async_host,
                    quyen: &quyen,
                };
                #[cfg(any(unix, windows))]
                let async_backend: Option<
                    std::rc::Rc<std::cell::RefCell<dyn vis_core::reactor::FrameReactorBackend>>,
                > = Some(async_rc);
                let out = if dung_vm {
                    // ST-20: đường **VM** — cùng `Show`/builtin/bảng ngữ nghĩa với interp.
                    // ST-23: cache theo hash closure; **luôn** nạp qua `load_verified`.
                    let khoa = cache::khoa_multi(&loaded.files, che_do);
                    let nguon_hash = vis_bytecode::format::source_hash(&text);
                    let tu_cache = if dung_cache {
                        cache::nap_co_phi_kiem(&khoa, &nguon_hash)
                    } else {
                        None
                    };
                    let (m, fee) = match tu_cache {
                        Some(x) => x,
                        None => {
                            // **VD-263**: kèm `TypeTable` để codegen thấy trường instantiation.
                            // **ST-290 (VD-273)**: lấy **cả** bảng phí để bật ngân sách mặc định;
                            // cache lưu artifact có trailer `VFEE` ⇒ lần sau khỏi tính lại.
                            match vis_bytecode::compile_kiem_voi_bang_co_phi_voi_bang_ghi(
                                &h.hir,
                                &h.symbols,
                                Some(&h.types),
                                &text,
                                &chan_doan,
                                &rec_ghi,
                            ) {
                                Ok((m, fee)) => {
                                    if dung_cache {
                                        let _ = cache::luu_co_phi(&khoa, &m, &fee);
                                    }
                                    (m, fee)
                                }
                                Err(e) => {
                                    // **ST-56b (VD-97 (5))**: in chẩn đoán **và** báo hiệu
                                    // lỗi để CLI **exit ≠ 0** (trước: in rồi exit 0 — im lặng).
                                    eprintln!("vis run --vm: codegen lỗi: {e}");
                                    return (String::new(), Vec::new(), 0, true, 1, None);
                                }
                            }
                        }
                    };
                    // **ST-290**: VM charge theo bảng phí của **đúng** module này.
                    vis_vm::vm_frame::dat_phi_lan_chay(fee);
                    if dump {
                        eprintln!("{}", vis_vm::dump::dump(&m));
                    }
                    let ngoai_host: Option<&mut dyn vis_core::host::Ngoai> =
                        if co_ngoai { Some(&mut runner) } else { None };
                    do_luong_chay(do_thoi_gian, || {
                        if la_async {
                            #[cfg(any(unix, windows))]
                            {
                                if workers > 1 {
                                    vis_vm::run_async_workers_with_full_hosts_caps(
                                        &m,
                                        &text,
                                        &prog_args,
                                        ngoai_host,
                                        Some(&mut fs),
                                        Some(&mut async_guard),
                                        Some(&mut dbg),
                                        &quyen.gia_tri(),
                                        workers,
                                        worker_budget.clone(),
                                        async_backend.clone(),
                                    )
                                } else {
                                    vis_vm::run_async_with_full_hosts_caps_backend_sys(
                                        &m,
                                        &text,
                                        &prog_args,
                                        ngoai_host,
                                        Some(&mut fs),
                                        Some(&mut async_guard),
                                        Some(&mut dbg),
                                        Some(&mut env_tho),
                                        Some(&mut io_tho),
                                        &quyen.gia_tri(),
                                        async_backend.clone(),
                                    )
                                }
                            }
                            #[cfg(not(any(unix, windows)))]
                            {
                                if workers > 1 {
                                    vis_vm::run_async_workers_with_full_hosts_caps(
                                        &m,
                                        &text,
                                        &prog_args,
                                        ngoai_host,
                                        Some(&mut fs),
                                        Some(&mut net),
                                        Some(&mut dbg),
                                        &quyen.gia_tri(),
                                        workers,
                                        worker_budget.clone(),
                                        // **ST-300m1**: wasm32 không có reactor frame ⇒ `None`.
                                        None,
                                    )
                                } else {
                                    vis_vm::run_async_with_full_hosts_caps_sys(
                                        &m,
                                        &text,
                                        &prog_args,
                                        ngoai_host,
                                        Some(&mut fs),
                                        Some(&mut net),
                                        Some(&mut dbg),
                                        Some(&mut env_tho),
                                        Some(&mut io_tho),
                                        &quyen.gia_tri(),
                                    )
                                }
                            }
                        } else {
                            if workers > 1 {
                                vis_vm::run_workers_parallel_vm_with_full_hosts_caps(
                                    &m,
                                    &text,
                                    &prog_args,
                                    ngoai_host,
                                    Some(&mut fs),
                                    Some(&mut net),
                                    Some(&mut dbg),
                                    &quyen.gia_tri(),
                                    workers,
                                    worker_budget.clone(),
                                )
                            } else {
                                vis_vm::run_with_full_hosts_caps_sys(
                                    &m,
                                    &text,
                                    &prog_args,
                                    ngoai_host,
                                    Some(&mut fs),
                                    Some(&mut net),
                                    Some(&mut dbg),
                                    Some(&mut env_tho),
                                    Some(&mut io_tho),
                                    Some(&mut rand_tho),
                                    &quyen.gia_tri(),
                                )
                            }
                        }
                    })
                } else if co_ngoai {
                    // ST-27: `.vish` với runner chương trình ngoài (chỉ CLI biết OS).
                    do_luong_chay(do_thoi_gian, || {
                        if la_async {
                            #[cfg(any(unix, windows))]
                            {
                                if workers > 1 {
                                    vis_interp::run_async_workers_with_hosts_caps_voi_bang_ghi(
                                        &text,
                                        &h.hir,
                                        &h.symbols,
                                        &h.types,
                                        &prog_args,
                                        Some(&mut runner),
                                        Some(&mut fs),
                                        Some(&mut async_guard),
                                        Some(&mut dbg),
                                        &quyen.gia_tri(),
                                        workers,
                                        worker_budget.clone(),
                                        async_backend.clone(),
                                        &rec_ghi,
                                    )
                                } else {
                                    vis_interp::run_async_with_hosts_caps_backend_sys_voi_bang_ghi(
                                        &text,
                                        &h.hir,
                                        &h.symbols,
                                        &h.types,
                                        &prog_args,
                                        Some(&mut runner),
                                        Some(&mut fs),
                                        Some(&mut async_guard),
                                        Some(&mut dbg),
                                        Some(&mut env_tho),
                                        Some(&mut io_tho),
                                        &quyen.gia_tri(),
                                        async_backend.clone(),
                                        &rec_ghi,
                                    )
                                }
                            }
                            #[cfg(not(any(unix, windows)))]
                            {
                                if workers > 1 {
                                    vis_interp::run_async_workers_with_hosts_caps_voi_bang_ghi(
                                        &text,
                                        &h.hir,
                                        &h.symbols,
                                        &h.types,
                                        &prog_args,
                                        Some(&mut runner),
                                        Some(&mut fs),
                                        Some(&mut net),
                                        Some(&mut dbg),
                                        &quyen.gia_tri(),
                                        workers,
                                        worker_budget.clone(),
                                        None,
                                        &rec_ghi,
                                    )
                                } else {
                                    vis_interp::run_async_with_hosts_caps_sys_voi_bang_ghi(
                                        &text,
                                        &h.hir,
                                        &h.symbols,
                                        &h.types,
                                        &prog_args,
                                        Some(&mut runner),
                                        Some(&mut fs),
                                        Some(&mut net),
                                        Some(&mut dbg),
                                        Some(&mut env_tho),
                                        Some(&mut io_tho),
                                        &quyen.gia_tri(),
                                        &rec_ghi,
                                    )
                                }
                            }
                        } else {
                            if workers > 1 {
                                vis_interp::run_workers_parallel_with_hosts_caps_voi_bang_ghi(
                                    &text,
                                    &h.hir,
                                    &h.symbols,
                                    &h.types,
                                    &prog_args,
                                    Some(&mut runner),
                                    Some(&mut fs),
                                    Some(&mut net),
                                    Some(&mut dbg),
                                    &quyen.gia_tri(),
                                    workers,
                                    worker_budget.clone(),
                                    &rec_ghi,
                                )
                            } else {
                                vis_interp::run_with_hosts_caps_sys_voi_bang_ghi(
                                    &text,
                                    &h.hir,
                                    &h.symbols,
                                    &h.types,
                                    &prog_args,
                                    Some(&mut runner),
                                    Some(&mut fs),
                                    Some(&mut net),
                                    Some(&mut dbg),
                                    Some(&mut env_tho),
                                    Some(&mut io_tho),
                                    Some(&mut rand_tho),
                                    &quyen.gia_tri(),
                                    &rec_ghi,
                                )
                            }
                        }
                    })
                } else {
                    // ST-33: `.vis` cũng có `std.fs` (không có chương trình ngoài).
                    do_luong_chay(do_thoi_gian, || {
                        if la_async {
                            #[cfg(any(unix, windows))]
                            {
                                if workers > 1 {
                                    vis_interp::run_async_workers_with_hosts_caps_voi_bang_ghi(
                                        &text,
                                        &h.hir,
                                        &h.symbols,
                                        &h.types,
                                        &prog_args,
                                        None,
                                        Some(&mut fs),
                                        Some(&mut async_guard),
                                        Some(&mut dbg),
                                        &quyen.gia_tri(),
                                        workers,
                                        worker_budget.clone(),
                                        async_backend.clone(),
                                        &rec_ghi,
                                    )
                                } else {
                                    vis_interp::run_async_with_hosts_caps_backend_sys_voi_bang_ghi(
                                        &text,
                                        &h.hir,
                                        &h.symbols,
                                        &h.types,
                                        &prog_args,
                                        None,
                                        Some(&mut fs),
                                        Some(&mut async_guard),
                                        Some(&mut dbg),
                                        Some(&mut env_tho),
                                        Some(&mut io_tho),
                                        &quyen.gia_tri(),
                                        async_backend.clone(),
                                        &rec_ghi,
                                    )
                                }
                            }
                            #[cfg(not(any(unix, windows)))]
                            {
                                if workers > 1 {
                                    vis_interp::run_async_workers_with_hosts_caps_voi_bang_ghi(
                                        &text,
                                        &h.hir,
                                        &h.symbols,
                                        &h.types,
                                        &prog_args,
                                        None,
                                        Some(&mut fs),
                                        Some(&mut net),
                                        Some(&mut dbg),
                                        &quyen.gia_tri(),
                                        workers,
                                        worker_budget.clone(),
                                        None,
                                        &rec_ghi,
                                    )
                                } else {
                                    vis_interp::run_async_with_hosts_caps_sys_voi_bang_ghi(
                                        &text,
                                        &h.hir,
                                        &h.symbols,
                                        &h.types,
                                        &prog_args,
                                        None,
                                        Some(&mut fs),
                                        Some(&mut net),
                                        Some(&mut dbg),
                                        Some(&mut env_tho),
                                        Some(&mut io_tho),
                                        &quyen.gia_tri(),
                                        &rec_ghi,
                                    )
                                }
                            }
                        } else {
                            if workers > 1 {
                                vis_interp::run_workers_parallel_with_hosts_caps_voi_bang_ghi(
                                    &text,
                                    &h.hir,
                                    &h.symbols,
                                    &h.types,
                                    &prog_args,
                                    None,
                                    Some(&mut fs),
                                    Some(&mut net),
                                    Some(&mut dbg),
                                    &quyen.gia_tri(),
                                    workers,
                                    worker_budget.clone(),
                                    &rec_ghi,
                                )
                            } else {
                                vis_interp::run_with_hosts_caps_sys_voi_bang_ghi(
                                    &text,
                                    &h.hir,
                                    &h.symbols,
                                    &h.types,
                                    &prog_args,
                                    None,
                                    Some(&mut fs),
                                    Some(&mut net),
                                    Some(&mut dbg),
                                    Some(&mut env_tho),
                                    Some(&mut io_tho),
                                    Some(&mut rand_tho),
                                    &quyen.gia_tri(),
                                    &rec_ghi,
                                )
                            }
                        }
                    })
                };
                // **VD-270**: tách kết quả đo khỏi `RunOutput` để xử lý như cũ.
                let (out, thoi_gian_us) = out;
                // **ST-290 (VD-273)** — hook **đo** cho quy trình nghiệm thu ngân sách: in số
                // đơn vị đã dùng **trên đúng luồng chạy** (thread-local). Bật `VIS_BUDGET_REPORT=1`.
                if std::env::var_os("VIS_BUDGET_REPORT").is_some() {
                    let used = if dung_vm {
                        vis_vm::vm_frame::da_dung_gan_nhat().max(0) as u64
                    } else {
                        vis_runtime::rt::fee::da_dung_phien()
                    };
                    match vis_runtime::rt::fee::gioi_han_phien() {
                        Some(limit) => eprintln!(
                            "# budget: used={used} limit={limit} file={}",
                            crate::cli::bundle::ten_hien(&tep)
                        ),
                        None => eprintln!(
                            "# budget: used={used} limit=unlimited file={}",
                            crate::cli::bundle::ten_hien(&tep)
                        ),
                    }
                }
                // **VD-241 §9**: kết thúc **phiên** Host ⇒ đóng mọi connection còn mở
                // (**không** auto-commit); rò chỉ cảnh báo ở chế độ diagnostics.
                let con_mo = vis_core::host::DbHost::db_cleanup(&mut dbg).unwrap_or(0);
                if explain_perms && con_mo > 0 {
                    eprintln!(
                        "SQLITE leak: {con_mo} connection chưa đóng (đã đóng khi kết thúc phiên)"
                    );
                }
                let d: Vec<(String, u32, u32, String, String)> = out
                    .diagnostics
                    .iter()
                    .map(|x| {
                        let (tep_that, line, col) =
                            vi_tri_runtime(&file_rel, &loaded.files, &tep, x);
                        (
                            x.code.short.to_string(),
                            line,
                            col,
                            x.message.clone(),
                            tep_that,
                        )
                    })
                    .collect();
                (out.stdout, d, out.steps, false, out.exit, thoi_gian_us)
            })
            .expect("không tạo được luồng chạy")
            .join()
            .expect("luồng chạy lỗi")
    });
    if loi_codegen {
        if tap {
            eprintln!(
                "not ok 1 - {} (codegen)",
                crate::cli::bundle::ten_hien(&tep)
            );
        }
        return ExitCode::from(1);
    }
    if !xuat_stdout(&stdout) {
        return ExitCode::from(2);
    }
    if diags.is_empty() {
        if tap {
            eprintln!(
                "ok 1 - {} (steps={})",
                crate::cli::bundle::ten_hien(&tep),
                steps
            );
        }
        // **VD-270**: dòng thời gian là **dòng cuối** trên stderr, sau cả dòng TAP `ok`.
        in_thoi_gian(do_thoi_gian, thoi_gian_us);
        ExitCode::from(exit_val as u8)
    } else {
        for (ma, line, col, msg, tep_that) in &diags {
            eprintln!("{tep_that}:{line}:{col}: error {ma}: {msg}");
        }
        if tap {
            eprintln!(
                "not ok 1 - {} ({}, steps={})",
                crate::cli::bundle::ten_hien(&tep),
                diags[0].0,
                steps
            );
        }
        // **VD-270**: trap/lỗi **lúc chạy** ⇒ runtime đã chạy ⇒ vẫn in dòng thời gian, sau TAP.
        in_thoi_gian(do_thoi_gian, thoi_gian_us);
        // `ma_thoat_khi_loi` có chữ ký cũ (4-tuple); bỏ trường tên tệp trước khi gọi.
        let ma_loi: Vec<(String, u32, u32, String)> = diags
            .iter()
            .map(|(ma, line, col, msg, _)| (ma.clone(), *line, *col, msg.clone()))
            .collect();
        ExitCode::from(ma_thoat_khi_loi(&ma_loi))
    }
}

#[cfg(test)]
mod st238_tests {
    use super::*;

    #[test]
    fn probe_khong_nuot_loi_cu_phap() {
        let bad = "fn main(:\n    print(\"x\")\n";
        assert_eq!(
            kiem_cu_phap_probe("bad.vis", bad, Mode::Script),
            Some(ExitCode::from(2)),
            "tệp sai cú pháp ⇒ exit 2"
        );
        let ok = "fn main():\n    print(\"x\")\n";
        assert_eq!(
            kiem_cu_phap_probe("ok.vis", ok, Mode::Script),
            None,
            "tệp hợp lệ ⇒ tiếp tục probe"
        );
    }
}
