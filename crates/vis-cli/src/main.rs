// SPDX-License-Identifier: MIT OR Apache-2.0
#![forbid(unsafe_code)]
//! `vis` — lệnh dòng ViScript. Vòng 1 (ST-02b) mới có `explain`.

use std::process::ExitCode;

mod cli;
// **ST-310b (VD-285)**: `vis repl` dùng chung thân với thư viện (test PTY giả/viterm).
mod repl;
// **ST-300b (VD-283)**: host native (quyền/FS/net/TLS/SQLite) sang `vis-host-native`; re-export
// module tại gốc để mọi `crate::quyen::…`/`crate::net::…`/`crate::db::…` cũ không đổi.
pub(crate) use vis_host_native::{db, fsmock, ngoai, quyen};
// **ST-296b**: `modules`/`cache`/`json_esc` (+ audit test) chuyển sang `vis-loader`; LSP sang
// `vis-lsp`. Re-export giữ nguyên mọi đường gọi `crate::modules::…`/`cache::…` trong crate này.
pub(crate) use cli::run_cmd::{dong_chan_doan, xuat_stdout};
pub(crate) use vis_core::json as json_esc;
pub(crate) use vis_loader::{cache, modules};
pub(crate) use vis_pkg::pkg;
use vis_syntax::Mode;
mod visbench;
mod vistest;

use vis_diag::{
    all_codes, long_help, long_labels, lookup_str, severity_label, Code, Lang, Severity,
};

fn usage_text() -> String {
    let mut s = String::new();
    s.push_str("dùng: vis --version | vis -V | vis explain [--json] [--long] [--lang vi|en|ja|zh|ko] <VSxxxx> | vis explain --list [--json] [--lang vi|en|ja|zh|ko] | vis explain --search <từ khoá> | vis run [--tap] [--stdin|-e <mã>] [--lang vi|en|ja|zh|ko] [--interp] [--time] [--profile <tệp>] [--strict-caps] <tệp.vis> [-- args…] | vis test [--interp] [--lang vi|en|ja|zh|ko] [--json] [--reporter tap|json|junit] [--junit] [--junit-out <path>] [--timeout <ms>] [--filter <substr>] [--fail-fast] [--strict-caps] [--list] [--repeat <N>] [--shuffle [--seed <u64>]] [--shard <I>/<N>] [--jobs <N>] [--slowest <N>] [--update-snapshots] [thư mục|tệp] | vis check [--syntax] [--no-extern] [--json [--with-help]] [--format text|json|sarif] [--lang vi|en|ja|zh|ko] <tệp…> | vis check --fix [--dry-run] <tệp…> | vis fix [--dry-run] <tệp…> | vis check --stdin [--syntax] [--no-extern] [--json [--with-help]] [--format text|json|sarif] [--lang vi|en|ja|zh|ko] | vis lint [--json] [--format text|json|sarif] [--allow <rule>] [--deny <rule>] [--fix] [--lang vi|en|ja|zh|ko] <tệp|thư-mục>… | vis fmt <tệp> | vis fmt --write <tệp…> | vis fmt --check [--json|--list|--diff|--stat] <tệp…> | vis fmt --normalize-space --normalize-use --line-width <N> <tệp…> | vis fmt --indent-report <tệp…> | vis fmt --stdin [--check [--json|--list|--diff|--stat]] [--mode script|command] [--line-width <N>] [--lang vi|en|ja|zh|ko] | vis bundle <tệp.vis> [-o ra.visb] [--verify] [--list] [--force] [--lang vi|en|ja|zh|ko] | vis watch [--poll <ms>] [--once] <check|run|test> <tệp|thư mục> [-- args…] | vis bench [--interp] [--lang vi|en|ja|zh|ko] [--filter <substr>] [--list] [--json] [--compare <baseline.json>] [--threshold <pct>] [--warmup <N>] [--iters <N>] [--samples <N>] [thư mục|tệp] | vis lsp --stdio | vis completion <bash|zsh|fish|powershell> | [cờ workspace sau lệnh (run/check/test/bench/fmt/doc/bundle): -p/--package <tên>, --offline, --locked, --frozen] | vis add|remove|sync|update | vis pkg lock|list|tree|verify|outdated|gc|pack|publish|vendor|keygen | vis cache [--path|--clear] | vis doctor [--json] | vis version [--json] | vis init [--lib|--bin] | vis new <dir> [--template bin|lib|cli|http|etl] | vis doc <path>|--std [--methods] [--format md|json|html] [--out <thư-mục>] [--public-only] [--module <tên>] [--search <từ khoá>] [--lang vi|en|ja|zh|ko] | vis repl [--lang vi|en|ja|zh|ko] [--format text|viterm] [--history <tệp>|--no-history] | vis plugin check|run <plugin.wasm> … [--lang vi|en|ja|zh|ko]");
    s.push('\n');
    s.push_str("  vis test --timeout <ms>: áp mọi ca — `test fn` và fixture `.out/.err`; quá hạn ⇒ kill + `not ok` (`quá hạn <ms> ms`), mặc định không giới hạn");
    s.push('\n');
    s.push_str("  vis test --update-snapshots (bí danh --snapshot-update): ghi đè/tạo `.snap` (stdout thô byte-chính-xác) cho fixture; không đi với --list hoặc --jobs > 1");
    s.push('\n');
    s
}

fn usage() -> ExitCode {
    eprint!("{}", usage_text());
    ExitCode::from(2)
}

fn usage_ok() -> ExitCode {
    print!("{}", usage_text());
    ExitCode::SUCCESS
}

/// **ST-922** — trợ giúp nhóm pkg/cap1 từ text duy nhất của vis-pkg.
fn usage_pkg_ok() -> ExitCode {
    print!("{}", pkg::dung_text());
    ExitCode::SUCCESS
}

/// **ST-78/ST-83**: trợ giúp riêng của `vis explain` — đúng số khối/số mã (đếm động) và **theo
/// `--lang`** (vi/en/ja); không viết cứng số.
///
/// **ST-316b (`#47`)**: chuỗi vi/en/ja nằm **một nguồn** trong `vis_diag::explain_help`; CLI chỉ in.
fn explain_text(lang: Lang) -> String {
    let h = vis_diag::explain_help(lang);
    format!("{}\n{}\n", h.usage, h.book)
}

fn usage_explain(lang: Lang) -> ExitCode {
    eprint!("{}", explain_text(lang));
    ExitCode::from(2)
}

fn usage_explain_ok(lang: Lang) -> ExitCode {
    print!("{}", explain_text(lang));
    ExitCode::SUCCESS
}

fn usage_cache_ok() -> ExitCode {
    print!("dùng: vis cache [--path|--clear]\n  --path   in thư mục cache bytecode\n  --clear  xoá tệp cache (*.vbc/.vbc.tmp)\n");
    ExitCode::SUCCESS
}

fn usage_lsp_ok() -> ExitCode {
    print!("dùng: vis lsp --stdio\n  --stdio  chạy LSP server trên stdin/stdout (mặc định)\n");
    ExitCode::SUCCESS
}

/// **ST-1120** — help riêng cho từng lệnh con (thay vì rơi về usage tổng).
fn help_lenh(cmd: &str) -> Option<ExitCode> {
    Some(match cmd {
        "explain" => usage_explain_ok(Lang::Vi),
        "run" => cli::run::usage_run_ok(),
        "test" => vistest::usage_ok(),
        "bench" => visbench::usage_ok(),
        "fmt" => cli::fmt::usage_fmt_ok(),
        "check" => cli::check::usage_check_ok(),
        "lint" => cli::lint::usage_ok(),
        "fix" => cli::fix::usage_ok(),
        "bundle" => cli::bundle::usage_bundle_ok(),
        "pkg" | "add" | "remove" | "sync" | "update" => usage_pkg_ok(),
        "doc" => cli::doc::usage_ok(),
        "watch" => cli::watch::usage_ok(),
        "cache" => usage_cache_ok(),
        "repl" => repl::usage_ok(),
        "plugin" => cli::plugin::usage_ok(),
        "lsp" => usage_lsp_ok(),
        "completion" => cli::completion::usage_ok(),
        "doctor" => cli::doctor::usage_ok(),
        "version" => cli::version::usage_ok(),
        "new" => cli::new::usage_ok(),
        "init" => cli::init::usage_ok(),
        _ => return None,
    })
}

/// **Sóng 179 (VD-576)** — `--help`/`-h`/`help` là yêu cầu trợ giúp, không phải lỗi dùng:
/// in ra **stdout**, exit **0** (trước đây mọi nhánh đều stderr+2). Quét tới `--` đầu tiên;
/// với nhóm pkg/cap1 quét qua cả token vị trí (vd `vis pkg list --help`).
fn tro_giup(args: &[String]) -> Option<ExitCode> {
    let a1 = args.first()?.as_str();
    let co = |a: &str| a == "--help" || a == "-h";
    if co(a1) || a1 == "help" {
        let cmd = args.get(1).map(String::as_str).unwrap_or("");
        return Some(help_lenh(cmd).unwrap_or_else(usage_ok));
    }
    for a in &args[1..] {
        if a == "--" {
            break;
        }
        if !a.starts_with('-') {
            if matches!(a1, "pkg" | "add" | "remove" | "sync" | "update") {
                continue;
            }
            break;
        }
        if co(a) {
            return Some(help_lenh(a1).unwrap_or_else(usage_ok));
        }
    }
    None
}

/// **VD-270** — mức của mã ở dạng **ổn định cho máy đọc** (không phụ thuộc `--lang`).
fn severity_json(sev: Severity) -> &'static str {
    match sev {
        Severity::Error => "error",
        Severity::Warning => "warning",
    }
}

/// **VD-270** — một mã trong `explain --list --json`: chỉ `code`/`severity`/`title`.
fn explain_json_ngan(c: &Code, lang: Lang) -> String {
    format!(
        "{{\"code\":\"{}\",\"severity\":\"{}\",\"title\":\"{}\"}}",
        c.short,
        severity_json(c.severity),
        json_esc::esc(c.message(lang))
    )
}

/// **VD-270** — một mã cho `explain --json`: `title` là câu ngắn của sổ, `body` là **đúng dòng
/// giải thích** của chế độ người đọc (không có `\n`). Sổ hiện chưa có mô tả dài riêng, nên
/// `body` là dạng đầy đủ của cùng thông điệp; khi sổ có thêm phần thân, chỉ đổi hàm này.
fn explain_json_mot(c: &Code, lang: Lang, long: bool) -> String {
    let than = format!(
        "{} — {}: {}",
        c.short,
        severity_label(c.severity, lang),
        c.message(lang)
    );
    let mut truong = format!(
        "\"code\":\"{}\",\"severity\":\"{}\",\"title\":\"{}\",\"body\":\"{}\"",
        c.short,
        severity_json(c.severity),
        json_esc::esc(c.message(lang)),
        json_esc::esc(&than)
    );
    if long {
        if let Some(h) = long_help(c.short, lang) {
            truong.push_str(&format!(
                ",\"cause\":\"{}\",\"fix\":\"{}\"",
                json_esc::esc(h.cause),
                json_esc::esc(h.fix)
            ));
        }
    }
    format!("{{{truong}}}")
}

fn main() -> ExitCode {
    // **ST-1273**: Windows mặc định stack main chỉ 1 MiB; nguồn lồng sâu (st886) làm tràn
    // stack trước khi parser kịp báo VS0201. Chạy toàn bộ CLI trong luồng stack lớn (64 MiB)
    // để mọi lệnh parse/check/fmt/run đều báo chẩn đoán thay vì abort (Linux/macOS giữ nguyên).
    let handle = std::thread::Builder::new()
        .name("vis-main".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(chay_cli);
    match handle {
        Ok(h) => match h.join() {
            Ok(code) => code,
            Err(panic) => std::panic::resume_unwind(panic),
        },
        Err(_) => chay_cli(),
    }
}

fn chay_cli() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(m) = tro_giup(&args) {
        return m;
    }
    match args.first().map(String::as_str) {
        // Hardening (A0): cờ phiên bản cấp cao nhất; không đụng `vis run --version`/lệnh con.
        Some("--version") | Some("-V") => {
            println!("vis {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        // ST-23: quản lý cache bytecode.
        Some("cache") => {
            // **ST-1117**: không nuốt đối số thừa (nhất là `--clear extra` không được xoá).
            if let Some(extra) = args.get(2) {
                eprintln!("vis cache: cờ lạ `{extra}` (dùng --clear | --path)");
                return ExitCode::from(2);
            }
            match args.get(1).map(String::as_str) {
                Some("--clear") => {
                    // **ST-1107**: không suy ra được thư mục cache là lỗi môi trường, không exit 0.
                    if cache::thu_muc().is_none() {
                        eprintln!("vis cache: không xác định được thư mục cache");
                        return ExitCode::from(2);
                    }
                    let n = cache::xoa();
                    eprintln!("vis cache: đã xoá {n} tệp");
                    ExitCode::from(0)
                }
                Some("--path") | None => match cache::thu_muc() {
                    Some(p) => {
                        println!("{}", p.display());
                        ExitCode::from(0)
                    }
                    None => {
                        eprintln!("vis cache: không xác định được thư mục cache");
                        ExitCode::from(2)
                    }
                },
                Some(khac) => {
                    eprintln!("vis cache: cờ lạ `{khac}` (dùng --clear | --path)");
                    ExitCode::from(2)
                }
            }
        }
        Some("explain") => {
            // **ST-680 (VD-730)**: `VIS_LANG=vi|en|ja` đặt ngôn ngữ **mặc định** cho sổ mã
            // `vis explain`; `--lang` thắng env; giá trị lạ **bỏ qua** (không làm hỏng CLI).
            // Chỉ ảnh hưởng `explain` — chẩn đoán runtime vẫn tiếng Việt (xem
            // `docs/chan-doan-da-ngu.md`).
            let env_lang = std::env::var("VIS_LANG").ok().and_then(|v| Lang::parse(&v));
            let mut lang = env_lang.unwrap_or(Lang::Vi);
            // **ST-796**: `[diagnostics] lang` trong `vis.toml` là mặc định cấp dự án cho
            // `explain` nếu không có `--lang`/`VIS_LANG` (CLI > env > tệp > vi).
            let mut lang_cli = false;
            // **ST-631 (VD-697)**: `--lang all` in cùng một mã (hoặc toàn sổ) bằng cả
            // vi/en/ja; mặc định và `--lang vi|en|ja|zh|ko` giữ nguyên từng byte.
            let mut all_lang = false;
            let mut list = false;
            // **VD-270**: đầu ra máy đọc — một dòng JSON nén; không trộn văn bản người đọc.
            let mut json_ra = false;
            // **ST-770a (VD-804)**: mô tả dài (nguyên nhân + cách sửa) cho mã hay gặp.
            let mut long = false;
            // **ST-773a (VD-807)**: tìm mã theo từ khoá trong câu mô tả (vi/en/ja).
            let mut tim: Option<String> = None;
            let mut ma: Option<String> = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--list" => list = true,
                    "--json" => json_ra = true,
                    "--long" => long = true,
                    "--search" => match args.get(i + 1) {
                        Some(v) if !v.trim().is_empty() && !v.starts_with('-') => {
                            tim = Some(v.trim().to_string());
                            i += 1;
                        }
                        _ => {
                            eprintln!("vis explain: `--search` cần từ khoá không rỗng");
                            return ExitCode::from(2);
                        }
                    },
                    "--lang" => match args.get(i + 1) {
                        Some(v) if v.eq_ignore_ascii_case("all") => {
                            all_lang = true;
                            i += 1; // bỏ qua giá trị ngôn ngữ
                        }
                        Some(v) => match Lang::parse(v) {
                            Some(l) => {
                                lang = l;
                                lang_cli = true;
                                i += 1; // bỏ qua giá trị ngôn ngữ
                            }
                            None => {
                                eprintln!(
                                    "vis explain: ngôn ngữ không hỗ trợ `{v}` (vi|en|ja|zh|ko|all)"
                                );
                                return ExitCode::from(2);
                            }
                        },
                        None => {
                            eprintln!("vis explain: `--lang` cần giá trị vi|en|ja|zh|ko|all");
                            return ExitCode::from(2);
                        }
                    },
                    a if a.starts_with('-') => {
                        eprintln!("vis explain: không hỗ trợ cờ `{a}`");
                        return usage_explain(lang);
                    }
                    a => ma = Some(a.to_string()),
                }
                i += 1;
            }
            // **ST-796**: chưa có `--lang`/`VIS_LANG` ⇒ thử `[diagnostics] lang` của dự án.
            if !lang_cli && !all_lang && env_lang.is_none() {
                if let Some(l) = lang_tu_vis_toml() {
                    lang = l;
                }
            }
            if let Some(q) = tim.as_ref() {
                if list || long || ma.is_some() {
                    eprintln!(
                        "vis explain: `--search` chỉ đi một mình (không đi với mã/`--list`/`--long`)"
                    );
                    return ExitCode::from(2);
                }
                if all_lang && json_ra {
                    eprintln!(
                        "vis explain: `--json` không hỗ trợ `--lang all` (chọn vi|en|ja|zh|ko)"
                    );
                    return ExitCode::from(2);
                }
                // **ST-1316 (VD-958)**: nhiều từ cách nhau bởi khoảng trắng ⇒ AND (mọi từ đều
                // phải khớp mã, câu mô tả ngắn, hoặc `cause`/`fix` của `--long` trong 5 ngôn ngữ).
                // **ST-1318 (VD-959)**: gồm cả mô tả dài `long_help` (nguyên nhân/cách sửa).
                let terms: Vec<String> = q
                    .to_lowercase()
                    .split_whitespace()
                    .map(str::to_string)
                    .collect();
                let khop: Vec<&Code> = all_codes()
                    .filter(|c| {
                        let short = c.short.to_lowercase();
                        terms.iter().all(|t| {
                            short.contains(t)
                                || [Lang::Vi, Lang::En, Lang::Ja, Lang::Zh, Lang::Ko]
                                    .iter()
                                    .any(|&l| {
                                        c.message(l).to_lowercase().contains(t)
                                            || long_help(c.short, l).is_some_and(|h| {
                                                h.cause.to_lowercase().contains(t)
                                                    || h.fix.to_lowercase().contains(t)
                                            })
                                    })
                        })
                    })
                    .collect();
                // **ST-773a (VD-807)**: không khớp ⇒ không in gì (kể cả header `--lang all`).
                if khop.is_empty() && !json_ra {
                    return ExitCode::SUCCESS;
                }
                if all_lang {
                    for (k, l) in [Lang::Vi, Lang::En, Lang::Ja, Lang::Zh, Lang::Ko]
                        .into_iter()
                        .enumerate()
                    {
                        if k > 0 {
                            println!();
                        }
                        let tag = match l {
                            Lang::Vi => "vi",
                            Lang::En => "en",
                            Lang::Ja => "ja",
                            Lang::Zh => "zh",
                            Lang::Ko => "ko",
                        };
                        println!("# {tag}");
                        for c in &khop {
                            println!(
                                "{}  {:<8} {}",
                                c.short,
                                severity_label(c.severity, l),
                                c.message(l)
                            );
                        }
                    }
                } else if json_ra {
                    let mut ra = String::from("{\"codes\":[");
                    for (n, c) in khop.iter().enumerate() {
                        if n > 0 {
                            ra.push(',');
                        }
                        ra.push_str(&explain_json_ngan(c, lang));
                    }
                    ra.push_str("]}");
                    println!("{ra}");
                } else {
                    for c in &khop {
                        println!(
                            "{}  {:<8} {}",
                            c.short,
                            severity_label(c.severity, lang),
                            c.message(lang)
                        );
                    }
                }
                return ExitCode::SUCCESS;
            }
            if list {
                // **ST-1117**: `--list` chỉ đi một mình; mã thừa không được bị nuốt im lặng.
                if ma.is_some() {
                    eprintln!("vis explain: `--list` chỉ đi một mình (không đi với mã)");
                    return ExitCode::from(2);
                }
                if long {
                    eprintln!("vis explain: `--long` chỉ đi với một mã (không đi với `--list`)");
                    return ExitCode::from(2);
                }
                if all_lang && json_ra {
                    eprintln!(
                        "vis explain: `--json` không hỗ trợ `--lang all` (chọn vi|en|ja|zh|ko)"
                    );
                    return ExitCode::from(2);
                }
                // `explain --list` phủ **cả ba** sổ đã cấp (01xx + 02xx + 03xx, VD-44 #7).
                if all_lang {
                    for (k, l) in [Lang::Vi, Lang::En, Lang::Ja, Lang::Zh, Lang::Ko]
                        .into_iter()
                        .enumerate()
                    {
                        if k > 0 {
                            println!();
                        }
                        let tag = match l {
                            Lang::Vi => "vi",
                            Lang::En => "en",
                            Lang::Ja => "ja",
                            Lang::Zh => "zh",
                            Lang::Ko => "ko",
                        };
                        println!("# {tag}");
                        for c in all_codes() {
                            println!(
                                "{}  {:<8} {}",
                                c.short,
                                severity_label(c.severity, l),
                                c.message(l)
                            );
                        }
                    }
                } else if json_ra {
                    let mut ra = String::from("{\"codes\":[");
                    for (n, c) in all_codes().enumerate() {
                        if n > 0 {
                            ra.push(',');
                        }
                        ra.push_str(&explain_json_ngan(c, lang));
                    }
                    ra.push_str("]}");
                    println!("{ra}");
                } else {
                    for c in all_codes() {
                        println!(
                            "{}  {:<8} {}",
                            c.short,
                            severity_label(c.severity, lang),
                            c.message(lang)
                        );
                    }
                }
                return ExitCode::SUCCESS;
            }
            match ma {
                None => usage_explain(lang),
                Some(code) => match lookup_str(&code) {
                    Some(c) => {
                        if all_lang && json_ra {
                            eprintln!(
                                "vis explain: `--json` không hỗ trợ `--lang all` (chọn vi|en|ja|zh|ko)"
                            );
                            return ExitCode::from(2);
                        }
                        if json_ra {
                            println!("{}", explain_json_mot(c, lang, long));
                        } else if all_lang {
                            // **ST-631 (VD-697)**: cùng một mã, ba ngôn ngữ liền nhau.
                            for (k, l) in [Lang::Vi, Lang::En, Lang::Ja, Lang::Zh, Lang::Ko]
                                .into_iter()
                                .enumerate()
                            {
                                if k > 0 && long {
                                    println!();
                                }
                                println!(
                                    "{} — {}: {}",
                                    c.short,
                                    severity_label(c.severity, l),
                                    c.message(l)
                                );
                                if long {
                                    if let Some(h) = long_help(c.short, l) {
                                        let (nhan, sua) = long_labels(l);
                                        println!("{nhan}: {}", h.cause);
                                        println!("{sua}: {}", h.fix);
                                    }
                                }
                            }
                        } else {
                            println!(
                                "{} — {}: {}",
                                c.short,
                                severity_label(c.severity, lang),
                                c.message(lang)
                            );
                            if long {
                                if let Some(h) = long_help(c.short, lang) {
                                    let (nhan, sua) = long_labels(lang);
                                    println!("{nhan}: {}", h.cause);
                                    println!("{sua}: {}", h.fix);
                                }
                            }
                        }
                        ExitCode::SUCCESS
                    }
                    None => {
                        // VD-20: exit 1 dành cho lỗi từ main; mã sai là **lỗi dùng** ⇒ 2.
                        eprintln!("vis: không có mã {code} trong sổ (SPEC-lex §7)");
                        ExitCode::from(2)
                    }
                },
            }
        }
        Some("run") => cli::run_cmd::run_run(&args[1..]),
        // **ST-711 (VD-762)**: đóng gói đồ thị module thành một tệp `.visb`.
        Some("bundle") => cli::bundle::run_bundle(&args[1..]),
        Some("watch") => cli::watch::run(&args[1..]),
        Some("check") => cli::check::run_check(&args[1..]),
        Some("lint") => cli::lint::run(&args[1..]),
        Some("fix") => cli::fix::run(&args[1..]),
        // VD-270: thông tin chẩn đoán tất định (không đọc môi trường/tệp/mạng).
        Some("doctor") => cli::doctor::run_doctor(&args[1..]),
        Some("version") => cli::version::run(&args[1..]),
        Some("init") => cli::init::run(&args[1..]),
        Some("new") => cli::new::run(&args[1..]),
        Some("doc") => cli::doc::run(&args[1..]),
        Some(cmd @ ("add" | "remove" | "sync" | "update")) => {
            let mut net = vis_host_native::net::Net::moi(false);
            pkg::run_cap1(cmd, &args[1..], &mut net)
        }
        Some("repl") => repl::run(&args[1..]),
        // ST-307 (VD-278/VD-283): plugin động WASI/WASM, tắt cứng ở --strict-caps/--sandbox.
        Some("plugin") => cli::plugin::run_plugin(&args[1..]),
        // ST-30: chạy bộ ca `test/sem/**` in TAP.
        Some("test") => vistest::run(&args[1..]),
        // **ST-878 (VD-904)**: đo micro-benchmark `bench fn` — `vis bench`.
        Some("bench") => visbench::run(&args[1..]),
        // ST-67 (VD-102): server LSP tối thiểu trên stdio (khung + JSON-RPC).
        Some("lsp") => vis_lsp::run(&args[1..]),
        Some("completion") => cli::completion::run(&args[1..]),
        // ST-70 (VD-101): registry **local** cho gói ViScript.
        Some("install") => {
            eprintln!(
                "{}: `vis install` đã gỡ ở 0.8 — dùng `vis sync` (lệnh cấp 1)",
                vis_diag::code(706)
            );
            ExitCode::from(2)
        }
        Some("pkg") => {
            // **ST-312d (VD-289)**: `vis-pkg` không còn phụ thuộc `vis-host-native`;
            // CLI tiêm host mạng thật tại biên.
            let mut net = vis_host_native::net::Net::moi(false);
            pkg::run(&args[1..], &mut net)
        }
        Some("fmt") => cli::fmt::run_fmt(&args[1..]),
        // **ST-426 (VD-507)**: `vis <tệp.vis|.vish|.visb> [-- args…]` tự định tuyến như `vis run`.
        _ if args
            .iter()
            .any(|a| a.ends_with(".vis") || a.ends_with(".vish") || a.ends_with(".visb")) =>
        {
            cli::run_cmd::run_run(&args)
        }
        _ => usage(),
    }
}

/// **ST-796** — `[diagnostics] lang` trong `vis.toml` gần thư mục hiện tại (parent-walk của
/// `doc_vis_toml`); lỗi đọc/parse bị bỏ qua để không làm hỏng `vis explain`.
fn lang_tu_vis_toml() -> Option<Lang> {
    let (_, t) = vis_pkg::pkg::vis_toml::doc_vis_toml(std::path::Path::new("."))
        .ok()
        .flatten()?;
    t.diag_lang.as_deref().and_then(Lang::parse)
}
