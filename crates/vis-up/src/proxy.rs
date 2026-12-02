// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-403b** — multi-call proxy `vis` (ADR-011 §2.2).

use crate::resolve;
use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, ExitCode};

/// Kiểm tra `argv[0]` có phải chế độ proxy `vis` hay không.
pub fn la_che_do_proxy(arg0: Option<&OsStr>) -> bool {
    let Some(a) = arg0 else { return false };
    let stem = std::path::Path::new(a)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    stem.eq_ignore_ascii_case("vis")
}

/// Chạy chế độ proxy: phân giải toolchain rồi chuyển tiếp sang `vis` đích.
pub fn chay_proxy(home: &Path, cwd: &Path, raw_args: &[String]) -> ExitCode {
    // Chống đệ quy
    let depth: u32 = std::env::var("VISUP_RECURSION_DEPTH")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    if depth >= 8 {
        eprintln!("visup: phát hiện đệ quy proxy (VISUP_RECURSION_DEPTH={depth} >= 8); dừng để tránh vòng lặp");
        return ExitCode::from(2);
    }

    let (plus, forwarded) = resolve::tach_plus_spec(raw_args);
    let ket_qua = match resolve::giai_quyet(home, cwd, raw_args) {
        Ok(k) => k,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };

    let target_vis = &ket_qua.vis_bin;
    if !target_vis.is_file() {
        eprintln!(
            "visup: toolchain `{}` chưa cài (không thấy `{}`); chạy `visup toolchain install {} --from-dir <dir>`",
            ket_qua.spec,
            target_vis.display(),
            ket_qua.spec
        );
        return ExitCode::from(2);
    }

    // Chống vòng lặp: current_exe trùng target_vis
    if let Ok(cur) = std::env::current_exe() {
        let cur_c = std::fs::canonicalize(&cur).unwrap_or(cur);
        let tgt_c = std::fs::canonicalize(target_vis).unwrap_or_else(|_| target_vis.clone());
        if cur_c == tgt_c {
            eprintln!(
                "visup: vòng lặp proxy: `{}` trỏ về chính nó; kiểm tra shim/toolchain",
                cur_c.display()
            );
            return ExitCode::from(2);
        }
    }

    let next_depth = depth.saturating_add(1).to_string();
    let _ = plus; // đã tước ở forwarded

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let err = Command::new(target_vis)
            .args(&forwarded)
            .env("VISUP_RECURSION_DEPTH", &next_depth)
            .exec();
        eprintln!("visup: không exec `{}`: {err}", target_vis.display());
        ExitCode::from(127)
    }

    #[cfg(not(unix))]
    {
        match Command::new(target_vis)
            .args(&forwarded)
            .env("VISUP_RECURSION_DEPTH", &next_depth)
            .status()
        {
            Ok(st) => exit_code_from_status(st),
            Err(e) => {
                eprintln!("visup: không chạy `{}`: {e}", target_vis.display());
                ExitCode::from(127)
            }
        }
    }
}

#[cfg(not(unix))]
fn exit_code_from_status(st: std::process::ExitStatus) -> ExitCode {
    match st.code() {
        Some(c) if (0..=255).contains(&c) => ExitCode::from(c as u8),
        Some(_) => ExitCode::from(1),
        None => ExitCode::from(1),
    }
}

/// Thực thi một binary vis với args, kế thừa stdio (dùng cho `visup run`).
pub fn chay_vis(target_vis: &Path, args: &[String], extra_depth: bool) -> ExitCode {
    let depth: u32 = std::env::var("VISUP_RECURSION_DEPTH")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let depth = if extra_depth {
        depth.saturating_add(1)
    } else {
        depth
    };
    let depth_s = depth.to_string();

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let err = Command::new(target_vis)
            .args(args)
            .env("VISUP_RECURSION_DEPTH", &depth_s)
            .exec();
        eprintln!("visup: không exec `{}`: {err}", target_vis.display());
        ExitCode::from(127)
    }
    #[cfg(not(unix))]
    {
        match Command::new(target_vis)
            .args(args)
            .env("VISUP_RECURSION_DEPTH", &depth_s)
            .status()
        {
            Ok(st) => exit_code_from_status(st),
            Err(e) => {
                eprintln!("visup: không chạy `{}`: {e}", target_vis.display());
                ExitCode::from(127)
            }
        }
    }
}
