// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1186 (VD-927 0.8-C)** — lệnh `vis fix`: alias mỏng cho `vis check --fix`.

use std::process::ExitCode;

fn usage_text() -> &'static str {
    "dùng: vis fix [--dry-run] [--syntax] [--no-extern] [--lang vi|en|ja|zh|ko] <tệp…> | vis fix --help\n  \
     tương đương `vis check --fix`: áp gợi ý sửa có cấu trúc (suggestion/use std) vào tệp;\n  \
     --dry-run chỉ liệt kê gợi ý (exit 1 nếu còn); tệp phải NFC/LF; không dùng với --json/--stdin."
}

pub(crate) fn usage_ok() -> ExitCode {
    println!("{}", usage_text());
    ExitCode::SUCCESS
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    if matches!(
        args.first().map(String::as_str),
        Some("--help") | Some("-h")
    ) {
        return usage_ok();
    }
    let mut a = Vec::with_capacity(args.len() + 1);
    a.push("--fix".to_string());
    a.extend(args.iter().cloned());
    crate::cli::check::run_check(&a)
}
