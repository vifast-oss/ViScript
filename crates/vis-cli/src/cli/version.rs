// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-270** — `vis version [--json]`: in phiên bản `vis` (một dòng) hoặc object JSON.

use std::process::ExitCode;

fn usage_text() -> &'static str {
    "dùng: vis version [--json]"
}

pub(crate) fn usage_ok() -> ExitCode {
    println!("{}", usage_text());
    ExitCode::SUCCESS
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    for a in args {
        if a != "--json" {
            eprintln!("vis version: không hỗ trợ đối số `{a}`");
            eprintln!("{}", usage_text());
            return ExitCode::from(2);
        }
    }
    if args.iter().any(|a| a == "--json") {
        println!(
            "{{\"name\":\"vis\",\"version\":\"{}\"}}",
            env!("CARGO_PKG_VERSION")
        );
    } else {
        println!("vis {}", env!("CARGO_PKG_VERSION"));
    }
    ExitCode::SUCCESS
}
