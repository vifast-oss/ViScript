// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A4** — phân tích cờ `vis run` (`doc_co`) + kiểu `Co`, tách khỏi `run_cmd.rs`
//! để giữ tệp ≤ 1.000 dòng. **Chỉ di chuyển mã**; mọi `return` thành `Err(ExitCode)` y hệt.

use super::*;

/// Tham số đã phân tích của `vis run` (tách khỏi `run_run` — **VD-764 A4**).
pub(super) struct Co {
    pub(super) tap: bool,
    pub(super) dung_vm: bool,
    pub(super) workers: usize,
    pub(super) da_dat_workers: bool,
    pub(super) dump: bool,
    pub(super) dung_cache: bool,
    pub(super) dump_deps: bool,
    pub(super) dry: bool,
    pub(super) sandbox_check: bool,
    pub(super) sandbox: bool,
    pub(super) grants: Vec<(String, String)>,
    pub(super) explain_perms: bool,
    pub(super) sqlite_debug: bool,
    pub(super) strict_caps: bool,
    pub(super) no_strict_caps: bool,
    pub(super) audit_caps: bool,
    pub(super) co_no_extern: bool,
    pub(super) stdin_ra: bool,
    pub(super) nguon_chuoi: bool,
    pub(super) ma_nguon: Option<String>,
    pub(super) do_thoi_gian: bool,
    /// **ST-1390 (ADR-040)**: đường dẫn báo cáo JSON của `--profile <tệp>`.
    pub(super) ho_so: Option<String>,
    pub(super) ngan_sach: NganSach,
    pub(super) tep: String,
    pub(super) tep_i: Option<usize>,
    pub(super) prog_args: Vec<String>,
    pub(super) mock_tep: Option<String>,
    /// **ST-825**: ngôn ngữ câu chẩn đoán (`--lang` > `VIS_LANG` > `vi`).
    pub(super) lang: vis_diag::Lang,
    /// **ST-869 (VD-894)**: cờ nội bộ `vis test` — chọn `test fn` trên đường dẫn tệp gốc.
    pub(super) test_entry: Option<String>,
    /// **ST-878 (VD-904)**: cờ nội bộ `vis bench` — biến `bench fn` thành runner đo.
    pub(super) bench_entry: Option<String>,
    pub(super) bench_warmup: u64,
    pub(super) bench_iters: u64,
}

/// Phân tích cờ + kiểm nguồn/tệp (phần đầu `run_run` cũ, **0 đổi thứ tự/không đổi câu lỗi**).
/// Trả `Err(mã thoát)` đúng như các `return` cũ.
pub(super) fn doc_co(rest: &[String]) -> Result<Co, ExitCode> {
    let env_lang = std::env::var("VIS_LANG")
        .ok()
        .and_then(|v| vis_diag::Lang::parse(&v));
    let mut lang = env_lang.unwrap_or(vis_diag::Lang::Vi);
    let mut lang_cli = false;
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
    // (`use pkg/...`) — khi đó in **một** dòng cảnh báo ra stderr.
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
    // **ST-1390 (ADR-040)**: `--profile <tệp>` — ghi báo cáo hồ sơ JSON sau khi runtime chạy.
    let mut ho_so: Option<String> = None;
    // **ST-290 (VD-273)**: ngân sách thực thi ngữ nghĩa — mặc định 40M, đổi bằng một trong hai cờ.
    let mut ngan_sach = NganSach::MacDinh;
    let mut da_chon_budget = false;
    let mut tep: Option<String> = None;
    // **ST-711 (VD-762)**: chỉ số token tệp trong `rest` — cần khi chạy lại gói `.visb`.
    let mut tep_i: Option<usize> = None;
    let mut prog_args: Vec<String> = Vec::new();
    let mut mock_tep: Option<String> = None;
    let mut test_entry: Option<String> = None;
    let mut bench_entry: Option<String> = None;
    let mut bench_warmup: u64 = 0;
    let mut bench_iters: u64 = 1;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--tap" => tap = true,
            // **ST-880b**: VM là **mặc định**; cờ legacy `--vm` đã gỡ khỏi CLI.
            // `--interp` chọn engine thông dịch HIR (tham chiếu/debug) — cùng ngữ nghĩa.
            "--interp" => dung_vm = false,
            // **ST-292 (P4)**: `--workers <N>` — N=1 giữ đường cũ; N=0/không phải số ⇒ lỗi dùng.
            "--workers" => {
                i += 1;
                let Some(v) = rest.get(i) else {
                    eprintln!("vis run: `--workers` cần số nguyên >= 1");
                    return Err(ExitCode::from(2));
                };
                match v.parse::<usize>() {
                    Ok(0) => {
                        eprintln!("vis run: `--workers 0` không hợp lệ (phải >= 1)");
                        return Err(ExitCode::from(2));
                    }
                    Ok(n) => {
                        workers = n;
                        da_dat_workers = true;
                    }
                    Err(_) => {
                        eprintln!("vis run: `--workers {v}` phải là số nguyên >= 1");
                        return Err(ExitCode::from(2));
                    }
                }
            }
            // **ST-869 (VD-894)**: nội bộ `vis test` — biến `test fn <tên>` thành `fn main` trong
            // bộ đệm, giữ nguyên đường dẫn tệp gốc khi nạp module. Không ghi vào usage công khai.
            "--test-entry" => {
                i += 1;
                let Some(v) = rest.get(i) else {
                    eprintln!("vis run: `--test-entry` cần tên `test fn`");
                    return Err(ExitCode::from(2));
                };
                test_entry = Some(v.clone());
            }
            // **ST-878 (VD-904)**: nội bộ `vis bench` — tên `bench fn` + số vòng warmup/iters
            // cho runner sinh trong bộ đệm (không ghi vào usage công khai).
            "--bench-entry" => {
                i += 1;
                let Some(v) = rest.get(i) else {
                    eprintln!("vis run: `--bench-entry` cần tên `bench fn`");
                    return Err(ExitCode::from(2));
                };
                bench_entry = Some(v.clone());
            }
            "--bench-warmup" => {
                i += 1;
                let Some(v) = rest.get(i) else {
                    eprintln!("vis run: `--bench-warmup` cần số nguyên >= 0");
                    return Err(ExitCode::from(2));
                };
                match v.parse::<u64>() {
                    Ok(n) => bench_warmup = n,
                    Err(_) => {
                        eprintln!("vis run: `--bench-warmup` cần số nguyên >= 0");
                        return Err(ExitCode::from(2));
                    }
                }
            }
            "--bench-iters" => {
                i += 1;
                let Some(v) = rest.get(i) else {
                    eprintln!("vis run: `--bench-iters` cần số nguyên >= 1");
                    return Err(ExitCode::from(2));
                };
                match v.parse::<u64>() {
                    Ok(n) if n >= 1 => bench_iters = n,
                    _ => {
                        eprintln!("vis run: `--bench-iters` cần số nguyên >= 1");
                        return Err(ExitCode::from(2));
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
                    return Err(ExitCode::from(2));
                };
                let Some((ten, duong)) = v.split_once('=') else {
                    eprintln!("vis run: `--grant {v}` phải dạng <tên>=<đường-dẫn>");
                    return Err(ExitCode::from(2));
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
                    return Err(ExitCode::from(2));
                };
                if ma_nguon.is_some() {
                    eprintln!("vis run: chỉ nhận một `-e`");
                    return Err(ExitCode::from(2));
                }
                ma_nguon = Some(code.clone());
            }
            // **VD-270**: đo đồng hồ tường quanh lời gọi runtime (xem `usage_run`/`in_thoi_gian`).
            "--time" => do_thoi_gian = true,
            // **ST-1390 (ADR-040)**: ghi hồ sơ JSON một dòng sau khi runtime chạy.
            "--profile" => {
                if ho_so.is_some() {
                    eprintln!("vis run: chỉ nhận **một** `--profile`");
                    return Err(usage_run());
                }
                i += 1;
                let Some(v) = rest.get(i) else {
                    eprintln!("vis run: `--profile` cần đường dẫn tệp");
                    return Err(usage_run());
                };
                if v.is_empty() || v.starts_with("--") {
                    eprintln!("vis run: `--profile` cần đường dẫn tệp");
                    return Err(usage_run());
                }
                ho_so = Some(v.clone());
            }
            a if a.starts_with("--profile=") => {
                if ho_so.is_some() {
                    eprintln!("vis run: chỉ nhận **một** `--profile`");
                    return Err(usage_run());
                }
                let v = &a["--profile=".len()..];
                if v.is_empty() {
                    eprintln!("vis run: `--profile` cần đường dẫn tệp không rỗng");
                    return Err(usage_run());
                }
                ho_so = Some(v.to_string());
            }
            // **ST-290 (VD-273)**: ngân sách ngữ nghĩa của lần chạy.
            "--max-budget" => {
                if da_chon_budget {
                    eprintln!("vis run: chỉ nhận **một** cờ ngân sách");
                    return Err(ExitCode::from(2));
                }
                i += 1;
                let Some(v) = rest.get(i) else {
                    eprintln!("vis run: `--max-budget` cần số nguyên dương");
                    return Err(ExitCode::from(2));
                };
                match doc_gioi_han(v) {
                    Ok(n) => ngan_sach = NganSach::GioiHan(n),
                    Err(e) => {
                        eprintln!("vis run: {e}");
                        return Err(ExitCode::from(2));
                    }
                }
                da_chon_budget = true;
            }
            "--unlimited-budget" => {
                if da_chon_budget {
                    eprintln!("vis run: chỉ nhận **một** cờ ngân sách");
                    return Err(ExitCode::from(2));
                }
                ngan_sach = NganSach::KhongGioiHan;
                da_chon_budget = true;
            }
            // ST-42: `FsHost` **mock tất định** từ kịch bản JSON (test hermetic).
            "--fs-mock" => {
                if i + 1 >= rest.len() {
                    eprintln!("vis run: `--fs-mock` cần đường dẫn tệp kịch bản");
                    return Err(ExitCode::from(2));
                }
                i += 1;
                mock_tep = Some(rest[i].clone());
            }
            "--" => {
                prog_args = rest[i + 1..].to_vec();
                break;
            }
            "--lang" => {
                i += 1;
                match rest.get(i).and_then(|v| vis_diag::Lang::parse(v)) {
                    Some(l) => {
                        lang = l;
                        lang_cli = true;
                    }
                    None => {
                        eprintln!("vis run: `--lang` cần vi|en|ja|zh|ko");
                        return Err(ExitCode::from(2));
                    }
                }
            }
            a if a.starts_with("--lang=") => match vis_diag::Lang::parse(&a["--lang=".len()..]) {
                Some(l) => {
                    lang = l;
                    lang_cli = true;
                }
                None => {
                    eprintln!("vis run: `--lang` cần vi|en|ja|zh|ko");
                    return Err(ExitCode::from(2));
                }
            },
            a if a.starts_with('-') => {
                eprintln!("vis run: không hỗ trợ cờ `{a}`");
                return Err(ExitCode::from(2));
            }
            a => {
                if tep.is_some() {
                    eprintln!("vis run: chỉ nhận **một** tệp");
                    return Err(ExitCode::from(2));
                }
                tep = Some(a.to_string());
                tep_i = Some(i);
            }
        }
        i += 1;
    }
    // **ST-1390 (ADR-040)**: `--profile` chỉ có nghĩa khi runtime chạy ⇒ không đi với các cờ
    // chỉ in/chẩn đoán rồi thoát (`--dry`, `--dump-bytecode`, `--dump-deps`).
    if ho_so.is_some() {
        for (bat, ten) in [
            (dump, "--dump-bytecode"),
            (dump_deps, "--dump-deps"),
            (dry, "--dry"),
        ] {
            if bat {
                eprintln!("vis run: `--profile` không đi với `{ten}`");
                return Err(usage_run());
            }
        }
    }
    // **VD-270/ST-426**: `--stdin`/`-e` là nguồn chương trình **riêng** — không lẫn với tệp.
    let nguon_chuoi = stdin_ra || ma_nguon.is_some();
    if stdin_ra && ma_nguon.is_some() {
        eprintln!("vis run: `--stdin` không đi với `-e`");
        return Err(usage_run());
    }
    if nguon_chuoi {
        if let Some(t) = &tep {
            eprintln!("vis run: `--stdin` không đi với tệp `{t}` (chỉ một nguồn chương trình)");
            return Err(usage_run());
        }
        // Ba cờ chỉ có nghĩa với **đường dẫn tệp**; stdin không có tên ổn định để in/nạp lại.
        for (bat, ten) in [
            (dump, "--dump-bytecode"),
            (dump_deps, "--dump-deps"),
            (dry, "--dry"),
        ] {
            if bat {
                eprintln!("vis run: không hỗ trợ `{ten}` khi dùng --stdin");
                return Err(usage_run());
            }
        }
    }
    let tep = match tep {
        Some(t) => t,
        None if nguon_chuoi => "-".to_string(),
        None => return Err(usage_run()),
    };
    // **ST-825**: `[diagnostics] lang` của `vis.toml` gần tệp script là mặc định cấp dự án
    // (sau `--lang`/`VIS_LANG`); stdin/`-e` không có thư mục ổn định ⇒ bỏ qua.
    if !lang_cli && env_lang.is_none() && !stdin_ra && !nguon_chuoi {
        if let Some(l) = crate::cli::check::lang_tu_duong(std::path::Path::new(&tep)) {
            lang = l;
        }
    }
    Ok(Co {
        tap,
        dung_vm,
        workers,
        da_dat_workers,
        dump,
        dung_cache,
        dump_deps,
        dry,
        sandbox_check,
        sandbox,
        grants,
        explain_perms,
        sqlite_debug,
        strict_caps,
        no_strict_caps,
        audit_caps,
        co_no_extern,
        stdin_ra,
        nguon_chuoi,
        ma_nguon,
        do_thoi_gian,
        ho_so,
        ngan_sach,
        tep,
        tep_i,
        prog_args,
        mock_tep,
        lang,
        test_entry,
        bench_entry,
        bench_warmup,
        bench_iters,
    })
}
