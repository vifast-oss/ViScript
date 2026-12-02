// SPDX-License-Identifier: MIT OR Apache-2.0
//! Binary `visup` — trình quản lý đa phiên bản ViScript (ADR-011).

#![forbid(unsafe_code)]

fn main() -> std::process::ExitCode {
    vis_up::cli::main_entry()
}
