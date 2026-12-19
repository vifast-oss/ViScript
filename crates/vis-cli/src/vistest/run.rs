// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-318e (VD-297)** — phân tích cờ CLI và điều phối `vis test` (`run`), tách nguyên văn
//! khỏi `vistest.rs` (R1 mềm, 0 đổi hành vi/byte TAP/JSON).

use std::path::PathBuf;
use std::process::ExitCode;

use super::*;

fn usage_text() -> String {
    let mut s = String::new();
    s.push_str("dùng: vis test [--interp] [--strict-caps] [--no-strict-caps] [--cap <spec>] [--timeout <ms>] [--json] [--reporter tap|json|junit] [--junit] [--json-out <path>] [--junit-out <path>] [--filter <substr>] [--fail-fast] [--list] [--repeat <N>] [--shuffle [--seed <u64>]] [--shard <I>/<N>] [--jobs <N>] [--slowest <N>] [--update-snapshots] [--lang vi|en|ja|zh|ko] [thư mục|tệp]");
    s.push('\n');
    s.push_str("  --filter <từ khoá>: chỉ chạy ca có tên `test fn` hoặc đường dẫn hiển thị khớp <từ khoá> (không phân biệt hoa/thường; nhiều từ cách nhau bởi khoảng trắng là AND); chuỗi rỗng hoặc không khớp ⇒ `1..0`, exit 0
  --list: chỉ in tên các ca đã chọn (mỗi dòng), không chạy; --list --json in {{\"tests\":[…]}}.");
    s.push('\n');
    s.push_str("  --reporter tap|json: chọn định dạng đầu ra (mặc định tap); `json` tương đương `--json`; không đi cùng giá trị xung đột với `--json`; lặp cờ hoặc giá trị lạ ⇒ exit 2");
    s.push('\n');
    s.push_str("  --timeout <ms>: giới hạn mỗi ca (test fn **và** fixture .out/.err) ≤ ms (≥ 50); quá hạn ⇒ kill + `not ok` với `quá hạn <ms> ms`; mặc định **không** giới hạn");
    s.push('\n');
    s.push_str("  --fail-fast: dừng sau ca `not ok` đầu tiên; kế hoạch TAP = số ca **đã chạy**");
    s.push('\n');
    s.push_str("  --repeat <N>: chạy mỗi ca đã chọn N lần (số nguyên ≥ 1, mặc định 1); N > 1 ⇒ mỗi lần lặp là một ca TAP/JSON tên `<tên> [k/N]`; --list bỏ qua --repeat (liệt kê một lần)");
    s.push('\n');
    s.push_str("  --shuffle [--seed <u64>]: xáo thứ tự ca đã chọn trước khi chạy/liệt kê; cùng seed ⇒ cùng thứ tự, mặc định seed 0; --seed chỉ dùng cùng --shuffle (thiếu/sai ⇒ exit 2)");
    s.push('\n');
    s.push_str("  --shard <I>/<N>: chỉ chạy phần I/N của ca đã chọn (1 ≤ I ≤ N); chia theo chỉ số sau --filter/--shuffle, trước --list/--repeat; N phần rời nhau, hợp = đủ tập");
    s.push('\n');
    s.push_str("  --jobs <N>: chạy N đơn vị (ca × lần lặp) song song (số nguyên ≥ 1, mặc định 1); kết quả/TAP/JSON in theo đúng thứ tự cũ; --fail-fast ngừng lập lịch sau lần đỏ đầu (đơn vị đang chạy vẫn xong ⇒ plan = số đã chạy); --list bỏ qua --jobs");
    s.push('\n');
    s.push_str("  --slowest <N>: sau TAP/JSON (stdout không đổi) in tối đa N đơn vị đã chạy lâu nhất ra stderr, giảm dần, hoà giữ thứ tự gốc: `# slowest: <ms> ms - <tên>` (dưới 1 ms dùng `<us> us`); N nguyên ≥ 1; không đi với --list");
    s.push('\n');
    s.push_str("  --update-snapshots (bí danh --snapshot-update): fixture có `<tên>.snap` ⇒ ghi đè `.snap` bằng stdout thô chính xác (chỉ khi exit khớp) và coi `ok`; fixture chưa có `.out/.snap/.err/.trap/.out_prefix` ⇒ tạo `.snap` mới; `.err`/`.trap`/`.out_prefix` giữ hành vi cũ (không dùng `.snap`); báo số tệp đã ghi ra stderr `# snapshots:`; không đi với `--list` hoặc `--jobs > 1`");
    s.push('\n');
    s
}

fn usage() -> ExitCode {
    eprint!("{}", usage_text());
    ExitCode::from(2)
}

pub(crate) fn usage_ok() -> ExitCode {
    print!("{}", usage_text());
    ExitCode::SUCCESS
}

pub fn run(args: &[String]) -> ExitCode {
    let args_vec;
    let args = match crate::cli::du_an::chuan_bi_test(args) {
        Ok(r) => {
            args_vec = r;
            &args_vec[..]
        }
        Err(e) => {
            eprintln!("vis test: {e}");
            return ExitCode::from(2);
        }
    };
    let mut vm = true;
    // ST-409b (VD-475, ADR-014 #33): strict-caps mặc định bật; --no-strict-caps là thoát hiểm alpha.
    let mut strict = true;
    // **ST-409e (`ADR-014` #33)**: `--cap <spec>` chuyển tiếp xuống tiến trình con.
    let mut caps: Vec<String> = Vec::new();
    // **ST-101**: `--json` — đầu ra máy đọc; không cờ ⇒ TAP y hệt.
    let mut json_ra = false;
    // **ST-1186 (VD-927 0.8-C)**: `--reporter tap|json` — tên chuẩn cho `--json` hiện có.
    let mut reporter: Option<String> = None;
    // **VD-270**: `--json-out <path>` — ghi cùng object JSON ra tệp, stdout vẫn TAP nếu không `--json`.
    let mut json_out: Option<String> = None;
    // **ST-1377 (0.13-6d)**: `--junit-out <path>` — ghi JUnit XML ra tệp, độc lập reporter stdout.
    let mut junit_out: Option<String> = None;
    // **ST-105 / VD-270**: `--timeout <ms>` (≥50) áp cho **cả `test fn` lẫn fixture `.out/.err`**
    // (xem `chay_mot_lan`); mặc định **không** giới hạn. **ST-324a (#88)**: quá hạn kill cả cây con.
    let mut timeout_han: Option<u64> = None;
    // **VD-267**: `--filter <substr>` — lọc **trước khi chạy**; `None` = chạy tất cả.
    let mut loc: Option<String> = None;
    // **VD-267**: `--fail-fast` — dừng sau ca `not ok` đầu tiên.
    let mut fail_fast = false;
    // **ST-281**: `--list` — chỉ in tên ca đã chọn, không chạy.
    let mut list = false;
    // **VD-270**: `--repeat <N>` — chạy mỗi ca đã chọn N lần (mặc định 1).
    let mut repeat: usize = 1;
    // **VD-270**: `--shuffle [--seed <u64>]` — xáo thứ tự ca đã chọn; seed mặc định 0.
    let mut shuffle = false;
    let mut seed: Option<u64> = None;
    // **VD-270**: `--shard <I>/<N>` — chỉ chạy phần `I` của `N` phần rời nhau (1-based).
    let mut shard: Option<(usize, usize)> = None;
    // **VD-270**: `--jobs <N>` — số worker song song; mặc định 1 (tuần tự, byte cũ).
    let mut jobs: Option<usize> = None;
    // **VD-270**: `--slowest <N>` — in N đơn vị chậm nhất ra stderr sau TAP/JSON.
    let mut slowest: Option<usize> = None;
    // **ST-1383 (0.13-6d, ADR-040)**: `--update-snapshots` — ghi/đè `.snap` của fixture.
    let mut update_snapshots = false;
    let mut lang: Option<vis_diag::Lang> = None;
    let mut duong: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            // **ST-880b**: VM là mặc định; cờ legacy `--vm` đã gỡ.
            // **ST-425 (VD-507)**: `--interp` chọn engine thông dịch HIR (mặc định là VM).
            "--interp" => vm = false,
            "--strict-caps" => {
                strict = true;
            }
            "--cap" => {
                let Some(spec) = args.get(i + 1) else {
                    eprintln!("vis test: `--cap` cần một đối số");
                    return ExitCode::from(2);
                };
                caps.push(spec.clone());
                i += 1;
            }
            "--no-strict-caps" => {
                strict = false;
            }
            "--lang" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis test: `--lang` cần một đối số");
                    return ExitCode::from(2);
                };
                let Some(l) = vis_diag::Lang::parse(v) else {
                    eprintln!("vis test: `--lang` không hợp lệ: `{v}` (vi|en|ja|zh|ko)");
                    return ExitCode::from(2);
                };
                lang = Some(l);
                i += 1;
            }
            a if a.starts_with("--lang=") => {
                let v = &a["--lang=".len()..];
                let Some(l) = vis_diag::Lang::parse(v) else {
                    eprintln!("vis test: `--lang` không hợp lệ: `{v}` (vi|en|ja|zh|ko)");
                    return ExitCode::from(2);
                };
                lang = Some(l);
            }
            "--json" => json_ra = true,
            "--junit" => {
                if reporter.is_some() {
                    eprintln!("vis test: `--reporter` lặp lại");
                    return ExitCode::from(2);
                }
                reporter = Some("junit".to_string());
            }
            "--reporter" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis test: `--reporter` cần `tap`, `json` hoặc `junit`");
                    return ExitCode::from(2);
                };
                if v != "tap" && v != "json" && v != "junit" {
                    eprintln!("vis test: `--reporter` không hợp lệ: `{v}` (tap|json|junit)");
                    return ExitCode::from(2);
                }
                if reporter.is_some() {
                    eprintln!("vis test: `--reporter` lặp lại");
                    return ExitCode::from(2);
                }
                reporter = Some(v.clone());
                i += 1;
            }
            s if s.starts_with("--reporter=") => {
                let v = &s["--reporter=".len()..];
                if v != "tap" && v != "json" && v != "junit" {
                    eprintln!("vis test: `--reporter` không hợp lệ: `{v}` (tap|json|junit)");
                    return ExitCode::from(2);
                }
                if reporter.is_some() {
                    eprintln!("vis test: `--reporter` lặp lại");
                    return ExitCode::from(2);
                }
                reporter = Some(v.to_string());
            }
            "--json-out" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis test: `--json-out` cần đường dẫn tệp");
                    return ExitCode::from(2);
                };
                if v.is_empty() {
                    eprintln!("vis test: `--json-out` cần đường dẫn tệp (rỗng)");
                    return ExitCode::from(2);
                }
                if json_out.is_some() {
                    eprintln!("vis test: `--json-out` lặp lại");
                    return ExitCode::from(2);
                }
                json_out = Some(v.clone());
                i += 1;
            }
            s if s.starts_with("--json-out=") => {
                let v = &s["--json-out=".len()..];
                if v.is_empty() {
                    eprintln!("vis test: `--json-out` cần đường dẫn tệp (rỗng)");
                    return ExitCode::from(2);
                }
                if json_out.is_some() {
                    eprintln!("vis test: `--json-out` lặp lại");
                    return ExitCode::from(2);
                }
                json_out = Some(v.to_string());
            }
            "--junit-out" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis test: `--junit-out` cần đường dẫn tệp");
                    return ExitCode::from(2);
                };
                if v.is_empty() {
                    eprintln!("vis test: `--junit-out` cần đường dẫn tệp (rỗng)");
                    return ExitCode::from(2);
                }
                if junit_out.is_some() {
                    eprintln!("vis test: `--junit-out` lặp lại");
                    return ExitCode::from(2);
                }
                junit_out = Some(v.clone());
                i += 1;
            }
            s if s.starts_with("--junit-out=") => {
                let v = &s["--junit-out=".len()..];
                if v.is_empty() {
                    eprintln!("vis test: `--junit-out` cần đường dẫn tệp (rỗng)");
                    return ExitCode::from(2);
                }
                if junit_out.is_some() {
                    eprintln!("vis test: `--junit-out` lặp lại");
                    return ExitCode::from(2);
                }
                junit_out = Some(v.to_string());
            }
            "--fail-fast" => fail_fast = true,
            "--list" => list = true,
            // **ST-1383 (0.13-6d)**: cập nhật/tạo `.snap` khi chạy fixture.
            "--update-snapshots" | "--snapshot-update" => update_snapshots = true,
            // **VD-270**: `--shuffle` không tham số; `--seed` là u64 (thiếu/sai ⇒ exit 2).
            "--shuffle" => shuffle = true,
            "--seed" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis test: `--seed` cần số nguyên u64 (0..=2^64-1)");
                    return ExitCode::from(2);
                };
                let Ok(n) = v.parse::<u64>() else {
                    eprintln!("vis test: `--seed` cần số nguyên u64 (0..=2^64-1), được `{v}`");
                    return ExitCode::from(2);
                };
                seed = Some(n);
                i += 1;
            }
            s if s.starts_with("--seed=") => {
                let v = &s["--seed=".len()..];
                let Ok(n) = v.parse::<u64>() else {
                    eprintln!("vis test: `--seed` cần số nguyên u64 (0..=2^64-1), được `{v}`");
                    return ExitCode::from(2);
                };
                seed = Some(n);
            }
            // **VD-270**: N sai (0, âm, không nguyên, thiếu) ⇒ exit 2; usage nêu `--repeat`.
            "--repeat" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis test: `--repeat` cần số nguyên ≥ 1");
                    return ExitCode::from(2);
                };
                let Ok(n) = v.parse::<usize>() else {
                    eprintln!("vis test: `--repeat` cần số nguyên ≥ 1, được `{v}`");
                    return ExitCode::from(2);
                };
                if n < 1 {
                    eprintln!("vis test: `--repeat` phải ≥ 1, được {n}");
                    return ExitCode::from(2);
                }
                repeat = n;
                i += 1;
            }
            // **VD-270**: `--shard <I>/<N>`; sai cú pháp/miền/lặp ⇒ exit 2, usage nêu `--shard`.
            "--shard" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis test: `--shard` cần `<I>/<N>` (1 ≤ I ≤ N)");
                    return ExitCode::from(2);
                };
                let Some((i_shard, n_shard)) = parse_shard(v) else {
                    eprintln!("vis test: `--shard` cần `<I>/<N>` (1 ≤ I ≤ N), được `{v}`");
                    return ExitCode::from(2);
                };
                if shard.is_some() {
                    eprintln!("vis test: `--shard` lặp lại");
                    return ExitCode::from(2);
                }
                shard = Some((i_shard, n_shard));
                i += 1;
            }
            s if s.starts_with("--shard=") => {
                let v = &s["--shard=".len()..];
                let Some((i_shard, n_shard)) = parse_shard(v) else {
                    eprintln!("vis test: `--shard` cần `<I>/<N>` (1 ≤ I ≤ N), được `{v}`");
                    return ExitCode::from(2);
                };
                if shard.is_some() {
                    eprintln!("vis test: `--shard` lặp lại");
                    return ExitCode::from(2);
                }
                shard = Some((i_shard, n_shard));
            }
            // **VD-270**: `--jobs <N>` — N sai (0, âm, không nguyên, thiếu) hoặc lặp cờ ⇒ exit 2,
            // thông điệp/usage nêu `--jobs`.
            "--jobs" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis test: `--jobs` cần số nguyên ≥ 1");
                    return ExitCode::from(2);
                };
                if jobs.is_some() {
                    eprintln!("vis test: `--jobs` lặp lại");
                    return ExitCode::from(2);
                }
                let Ok(n) = v.parse::<usize>() else {
                    eprintln!("vis test: `--jobs` cần số nguyên ≥ 1, được `{v}`");
                    return ExitCode::from(2);
                };
                if n < 1 {
                    eprintln!("vis test: `--jobs` phải ≥ 1, được {n}");
                    return ExitCode::from(2);
                }
                jobs = Some(n);
                i += 1;
            }
            s if s.starts_with("--jobs=") => {
                if jobs.is_some() {
                    eprintln!("vis test: `--jobs` lặp lại");
                    return ExitCode::from(2);
                }
                let v = &s["--jobs=".len()..];
                let Ok(n) = v.parse::<usize>() else {
                    eprintln!("vis test: `--jobs` cần số nguyên ≥ 1, được `{v}`");
                    return ExitCode::from(2);
                };
                if n < 1 {
                    eprintln!("vis test: `--jobs` phải ≥ 1, được {n}");
                    return ExitCode::from(2);
                }
                jobs = Some(n);
            }
            // **VD-270**: `--slowest <N>` — N sai (0, âm, không nguyên, thiếu) hoặc lặp cờ ⇒
            // exit 2, thông điệp/usage nêu `--slowest`.
            "--slowest" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis test: `--slowest` cần số nguyên ≥ 1");
                    return ExitCode::from(2);
                };
                if slowest.is_some() {
                    eprintln!("vis test: `--slowest` lặp lại");
                    return ExitCode::from(2);
                }
                let Ok(n) = v.parse::<usize>() else {
                    eprintln!("vis test: `--slowest` cần số nguyên ≥ 1, được `{v}`");
                    return ExitCode::from(2);
                };
                if n < 1 {
                    eprintln!("vis test: `--slowest` phải ≥ 1, được {n}");
                    return ExitCode::from(2);
                }
                slowest = Some(n);
                i += 1;
            }
            s if s.starts_with("--slowest=") => {
                if slowest.is_some() {
                    eprintln!("vis test: `--slowest` lặp lại");
                    return ExitCode::from(2);
                }
                let v = &s["--slowest=".len()..];
                let Ok(n) = v.parse::<usize>() else {
                    eprintln!("vis test: `--slowest` cần số nguyên ≥ 1, được `{v}`");
                    return ExitCode::from(2);
                };
                if n < 1 {
                    eprintln!("vis test: `--slowest` phải ≥ 1, được {n}");
                    return ExitCode::from(2);
                }
                slowest = Some(n);
            }
            "--filter" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis test: `--filter` cần chuỗi con");
                    return ExitCode::from(2);
                };
                if v.starts_with('-') {
                    eprintln!(
                        "vis test: `--filter` cần chuỗi con (gặp `{v}`; dùng --filter=<substr> nếu chuỗi bắt đầu bằng `-`)"
                    );
                    return ExitCode::from(2);
                }
                loc = Some(v.clone());
                i += 1;
            }
            s if s.starts_with("--filter=") => {
                loc = Some(s["--filter=".len()..].to_string());
            }
            "--timeout" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("vis test: `--timeout` cần số nguyên ≥ 50 (ms)");
                    return ExitCode::from(2);
                };
                let Ok(ms) = v.parse::<u64>() else {
                    eprintln!("vis test: `--timeout` cần số nguyên ≥ 50 (ms), được `{v}`");
                    return ExitCode::from(2);
                };
                if ms < 50 {
                    eprintln!("vis test: `--timeout` phải ≥ 50 ms, được {ms}");
                    return ExitCode::from(2);
                }
                timeout_han = Some(ms);
                i += 1;
            }
            "-h" | "--help" => return usage_ok(),
            s if s.starts_with('-') => {
                eprintln!("vis test: không hỗ trợ cờ `{s}`");
                return usage();
            }
            s => duong = Some(PathBuf::from(s)),
        }
        i += 1;
    }
    let mut junit_ra = false;
    if let Some(r) = &reporter {
        if r == "json" {
            json_ra = true;
        } else if r == "junit" {
            if json_ra {
                eprintln!("vis test: `--reporter junit` không đi với `--json`");
                return ExitCode::from(2);
            }
            junit_ra = true;
        } else if json_ra {
            eprintln!("vis test: `--reporter tap` không đi với `--json`");
            return ExitCode::from(2);
        }
    }
    // **VD-270**: `--json-out` không đi với `--list` (hai đầu ra máy khác khuôn).
    if json_out.is_some() && list {
        eprintln!("vis test: `--json-out` không đi với `--list`");
        return ExitCode::from(2);
    }
    // **ST-1377**: `--junit`/`--junit-out` không đi với `--list` (không có ca nào chạy).
    if (junit_ra || junit_out.is_some()) && list {
        eprintln!("vis test: `--junit`/`--junit-out` không đi với `--list`");
        return ExitCode::from(2);
    }
    // **VD-270**: `--slowest` cần ca **đã chạy**; `--list` không chạy ⇒ không có thời gian.
    if slowest.is_some() && list {
        eprintln!("vis test: `--slowest` không đi với `--list` (không có ca nào chạy)");
        return ExitCode::from(2);
    }
    // **ST-1383 (0.13-6d)**: `--update-snapshots` không đi với `--list` (không chạy ca nào) và
    // không đi với `--jobs > 1` (ghi tệp `.snap` tuần tự, tránh tranh chấp nhiều worker).
    if update_snapshots && list {
        eprintln!("vis test: `--update-snapshots` không đi với `--list`");
        return ExitCode::from(2);
    }
    if update_snapshots && jobs.is_some_and(|n| n > 1) {
        eprintln!("vis test: `--update-snapshots` không đi với `--jobs > 1` (ghi `.snap` tuần tự)");
        return ExitCode::from(2);
    }
    // **VD-270**: `--seed` chỉ có nghĩa khi xáo; thiếu `--shuffle` ⇒ lỗi dùng (exit 2).
    if seed.is_some() && !shuffle {
        eprintln!("vis test: `--seed` chỉ dùng cùng `--shuffle`");
        return ExitCode::from(2);
    }
    let goc = match duong {
        Some(p) => {
            if !p.exists() {
                eprintln!("vis test: không có đường dẫn `{}`", p.display());
                return ExitCode::from(2);
            }
            p
        }
        None => {
            match tim_mac_dinh() {
                Some(p) => p,
                None => {
                    eprintln!("vis test: không tìm thấy `test/sem` (chạy ở gốc repo hoặc truyền đường dẫn)");
                    return ExitCode::from(2);
                }
            }
        }
    };
    let mut files: Vec<PathBuf> = Vec::new();
    if goc.is_dir() {
        gom(&goc, &mut files);
    } else {
        files.push(goc.clone());
    }
    // **ST-79 (VD-108)**: tệp có `test fn` ⇒ **mỗi test một ca TAP** (chạy bằng bản sao đổi
    // `test fn <tên>` → `fn main`); tệp thường giữ nguyên hành vi fixture `.out`/`.err`.
    // **VD-267**: áp `--filter` **tại đây**, trước mọi lần chạy ⇒ ca bị loại không có tác dụng phụ.
    let loc = loc.as_deref();
    // **ST-1337 (VD-976)**: không phân biệt hoa/thường; nhiều từ khoảng trắng là AND, mỗi từ
    // khớp tên `test fn` hoặc đường dẫn hiển thị; chuỗi rỗng/toàn khoảng trắng ⇒ chọn 0 ca.
    let loc_terms: Vec<String> = loc
        .map(|f| {
            f.to_lowercase()
                .split_whitespace()
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let loc_rong = loc.is_some() && loc_terms.is_empty();
    let chon = |ten: Option<&str>, duong: &str| -> bool {
        if loc.is_none() {
            return true;
        }
        if loc_rong {
            return false;
        }
        let ten_l = ten.map(str::to_lowercase).unwrap_or_default();
        let duong_l = duong.to_lowercase();
        loc_terms
            .iter()
            .all(|t| ten_l.contains(t) || duong_l.contains(t))
    };
    let mut ca: Vec<(PathBuf, Option<String>)> = Vec::new();
    for p in files {
        let text = doc_tep_test(&p).unwrap_or_default();
        let tests = ds_test(&text);
        if tests.is_empty() {
            let rel = p.strip_prefix(&goc).unwrap_or(&p);
            // Tên hiển thị của **một tệp** (gốc = chính tệp) là rỗng; khi lọc dùng đường dẫn đã
            // truyền để `--filter <tên-tệp>` vẫn khớp. Tên in ra TAP giữ nguyên hành vi cũ.
            let ten_loc = if rel.as_os_str().is_empty() {
                p.to_string_lossy().to_string()
            } else {
                rel.to_string_lossy().to_string()
            };
            if chon(None, &ten_loc) {
                ca.push((p, None));
            }
        } else {
            // **ST-1186 (VD-927 0.8-C)**: `--filter` khớp tên `test fn` **hoặc** đường dẫn
            // hiển thị như usage hứa (nhất quán nhánh fixture và `vis bench --filter`).
            let rel = p.strip_prefix(&goc).unwrap_or(&p);
            let ten_loc = if rel.as_os_str().is_empty() {
                p.to_string_lossy().to_string()
            } else {
                rel.to_string_lossy().to_string()
            };
            for (ten, _test_span, _name_span) in tests {
                if !chon(Some(&ten), &ten_loc) {
                    continue;
                }
                ca.push((p.clone(), Some(ten)));
            }
        }
    }
    // **VD-270**: xáo **ca đã chọn** (sau `--filter`), trước `--list` và trước vòng lặp
    // ca-trước-lặp-sau; không cờ ⇒ thứ tự cũ nguyên byte.
    if shuffle {
        xao_tron(&mut ca, seed.unwrap_or(0));
    }
    // **VD-270**: `--shard I/N` — sau `--filter`/`--shuffle`, trước `--list`/`--repeat`; các
    // phần rời nhau và hợp đúng tập đã chọn.
    if let Some((i_shard, n_shard)) = shard {
        ca = ca
            .into_iter()
            .enumerate()
            .filter(|(idx, _)| idx % n_shard == i_shard - 1)
            .map(|(_, c)| c)
            .collect();
    }
    if list {
        let mut tens: Vec<String> = Vec::new();
        for (p, bai) in &ca {
            let ten = match bai {
                Some(ten) => ten.clone(),
                None => {
                    let rel = p.strip_prefix(&goc).unwrap_or(p);
                    if rel.as_os_str().is_empty() {
                        p.to_string_lossy().to_string()
                    } else {
                        rel.to_string_lossy().to_string()
                    }
                }
            };
            tens.push(ten);
        }
        if json_ra {
            let ds: Vec<String> = tens
                .iter()
                .map(|t| format!("\"{}\"", esc_json(t)))
                .collect();
            println!("{{\"tests\":[{}]}}", ds.join(","));
        } else {
            for ten in &tens {
                println!("{ten}");
            }
        }
        return ExitCode::SUCCESS;
    }
    // **ST-1050**: chặn tổng đơn vị (ca × lần lặp) khổng lồ trước khi cấp phát/ spawn.
    if ca.len().checked_mul(repeat).is_none_or(|n| n > 1_000_000) {
        eprintln!(
            "vis test: tổng đơn vị ca × --repeat vượt trần 1000000 — giảm --repeat hoặc --filter"
        );
        return ExitCode::from(2);
    }
    let mut than = String::new();
    let mut hong = 0usize;
    let mut cases: Vec<CaJson> = Vec::new();
    // **VD-270**: mọi đơn vị (ca × lần lặp) chạy tuần tự khi `--jobs 1` (giữ nguyên byte), song
    // song khi `--jobs > 1`; kết quả vẫn nằm đúng ô theo **thứ tự gốc** nên phần in bên dưới
    // không đổi thứ tự.
    let cfg = CauHinhChay {
        caps: &caps,
        goc: &goc,
        vm,
        strict,
        timeout_han,
        repeat,
        jobs: jobs.unwrap_or(1),
        fail_fast,
        lang,
        update_snap: update_snapshots,
    };
    let ket_qua = if cfg.jobs <= 1 {
        chay_tuan_tu(&ca, &cfg)
    } else {
        chay_song_song(&ca, &cfg)
    };
    // **VD-270** (`--slowest`): chỉ giữ thời gian của **đơn vị đã chạy** (đúng thứ tự gốc);
    // `--fail-fast` để đuôi `None` nên không bao giờ lọt vào báo cáo.
    let mut thoi_gian_ds: Vec<(String, std::time::Duration)> = Vec::new();
    let mut snap_da_ghi = 0usize;
    for (ten, kq, thoi_gian) in ket_qua.into_iter().flatten() {
        let so = cases.len() + 1;
        if kq.snap_ghi {
            snap_da_ghi += 1;
        }
        if kq.ok {
            than.push_str(&format!("ok {so} - {ten}\n"));
        } else {
            hong += 1;
            than.push_str(&format!("not ok {so} - {ten}\n# {}\n", kq.chi_tiet));
        }
        thoi_gian_ds.push((ten.clone(), thoi_gian));
        cases.push(CaJson {
            ten,
            ok: kq.ok,
            msg: kq.msg,
        });
    }
    let mut tap = String::new();
    tap.push_str("TAP version 13\n");
    // **VD-267/VD-270**: kế hoạch đếm **lần lặp đã chạy** (với `--fail-fast` dừng giữa chừng,
    // TAP vẫn hợp lệ); không có `--fail-fast` thì số đã chạy = số ca đã chọn × N.
    tap.push_str(&format!("1..{}\n", cases.len()));
    tap.push_str(&than);
    let body = if json_ra || json_out.is_some() {
        Some(json_body(&cases, hong))
    } else {
        None
    };
    let xml = if junit_ra || junit_out.is_some() {
        Some(junit_body(&cases, hong, &thoi_gian_ds))
    } else {
        None
    };
    if let Some(path) = json_out.as_deref() {
        if let Err(e) = std::fs::write(path, body.as_deref().unwrap_or_default()) {
            eprintln!("vis test: không ghi được `{path}`: {e}");
            return ExitCode::from(2);
        }
    }
    if let Some(path) = junit_out.as_deref() {
        if let Err(e) = std::fs::write(path, xml.as_deref().unwrap_or_default()) {
            eprintln!("vis test: không ghi được `{path}`: {e}");
            return ExitCode::from(2);
        }
    }
    if json_ra {
        print!("{}", body.as_deref().unwrap_or_default());
    } else if junit_ra {
        print!("{}", xml.as_deref().unwrap_or_default());
    } else {
        print!("{tap}");
    }
    // **ST-1383 (0.13-6d)**: chỉ khi có `--update-snapshots` mới báo số `.snap` đã ghi (stderr,
    // không đổi TAP/JSON stdout; không cờ ⇒ không in gì thêm).
    if update_snapshots {
        eprintln!("# snapshots: đã ghi {snap_da_ghi} tệp .snap");
    }
    // **VD-270** (`--slowest`): sau TAP/JSON, **chỉ stderr**, tối đa N dòng, giảm dần; hoà giữ
    // thứ tự gốc nhờ `sort_by_key` ổn định. Không cờ ⇒ không in gì thêm.
    if let Some(n) = slowest {
        for (ten, tg) in sap_xep_slowest(thoi_gian_ds, n) {
            eprintln!("# slowest: {} - {ten}", dinh_dang_thoi_gian(tg));
        }
    }
    if hong > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
