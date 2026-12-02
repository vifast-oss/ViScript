// SPDX-License-Identifier: MIT OR Apache-2.0
//! CLI `visup` — điều phối proxy và lệnh quản lý toolchain.

use std::process::ExitCode;

/// Điểm vào chính của binary `visup`.
pub fn main_entry() -> ExitCode {
    // ST-403b/403c sẽ bổ sung proxy dispatch và đầy đủ lệnh.
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("visup {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--help" || a == "-h") || args.len() <= 1 {
        in_tro_giup();
        return if args.len() <= 1 {
            ExitCode::from(2)
        } else {
            ExitCode::SUCCESS
        };
    }
    eprintln!(
        "visup: lệnh chưa được hỗ trợ ở Pha 1 stub: {:?}",
        &args[1..]
    );
    ExitCode::from(2)
}

fn in_tro_giup() {
    eprintln!(
        "visup {} — trình quản lý đa phiên bản ViScript",
        env!("CARGO_PKG_VERSION")
    );
    eprintln!("dùng: visup <lệnh> [tham số]");
}
