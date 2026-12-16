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

fn doc_depth() -> u32 {
    std::env::var("VISUP_RECURSION_DEPTH")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

/// A5 (ST-403d): kiểm chống đệ quy chung cho proxy và `visup run`.
fn kiem_chong_de_quy(target_vis: &Path, depth: u32) -> Result<(), ExitCode> {
    if depth >= 8 {
        eprintln!(
            "visup: phát hiện đệ quy proxy (VISUP_RECURSION_DEPTH={depth} >= 8); dừng để tránh vòng lặp"
        );
        return Err(ExitCode::from(2));
    }
    if let Ok(cur) = std::env::current_exe() {
        let cur_c = std::fs::canonicalize(&cur).unwrap_or(cur);
        let tgt_c = std::fs::canonicalize(target_vis).unwrap_or_else(|_| target_vis.to_path_buf());
        if cur_c == tgt_c {
            eprintln!(
                "visup: vòng lặp proxy: `{}` trỏ về chính nó; kiểm tra shim/toolchain",
                cur_c.display()
            );
            return Err(ExitCode::from(2));
        }
    }
    Ok(())
}

/// Chạy chế độ proxy: phân giải toolchain rồi chuyển tiếp sang `vis` đích.
pub fn chay_proxy(home: &Path, cwd: &Path, raw_args: &[String]) -> ExitCode {
    let depth = doc_depth();
    let (_plus, forwarded) = resolve::tach_plus_spec(raw_args);
    let ket_qua = match resolve::giai_quyet(home, cwd, raw_args) {
        Ok(k) => k,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };

    let mut ket_qua = ket_qua;
    if !ket_qua.vis_bin.is_file() {
        let st = crate::settings::Settings::load(&crate::settings::settings_path(home))
            .unwrap_or_default();
        let auto = st.auto_install
            || std::env::var("VIS_AUTO_INSTALL")
                .map(|v| matches!(v.as_str(), "1" | "true" | "yes" | "on"))
                .unwrap_or(false);
        if auto {
            let dist = crate::net::dist_server(&st);
            let keys = crate::sig::thu_thap_khoa(&[]);
            match crate::self_cmd::cai_online(
                home,
                &ket_qua.spec,
                &dist,
                &keys,
                crate::sig::doc_allow_unsigned_env(),
            ) {
                Ok(v) => {
                    eprintln!("visup: auto_install đã cài toolchain {v}");
                    // Nạp lại phân giải: nếu spec là kênh (`stable`) vừa được
                    // ghi `channels/stable`, đường dẫn toolchain đổi sang <version>.
                    if let Ok(k) = resolve::giai_quyet(home, cwd, raw_args) {
                        ket_qua = k;
                    }
                }
                Err(e) => {
                    eprintln!("visup: auto_install thất bại cho `{}`: {e}", ket_qua.spec);
                    return ExitCode::from(2);
                }
            }
        }
        if !ket_qua.vis_bin.is_file() {
            eprintln!(
                "visup: toolchain `{}` chưa cài (không thấy `{}`); chạy `visup install {}`",
                ket_qua.spec,
                ket_qua.vis_bin.display(),
                ket_qua.spec
            );
            return ExitCode::from(2);
        }
    }
    let target_vis = &ket_qua.vis_bin;

    if let Err(c) = kiem_chong_de_quy(target_vis, depth) {
        return c;
    }

    let next_depth = depth.saturating_add(1).to_string();
    thuc_thi(target_vis, &forwarded, &next_depth)
}

#[cfg(not(unix))]
fn exit_code_from_status(st: std::process::ExitStatus) -> ExitCode {
    match st.code() {
        Some(c) if (0..=255).contains(&c) => ExitCode::from(c as u8),
        Some(_) => ExitCode::from(1),
        None => ExitCode::from(1),
    }
}

fn thuc_thi(target_vis: &Path, args: &[String], depth_s: &str) -> ExitCode {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let err = Command::new(target_vis)
            .args(args)
            .env("VISUP_RECURSION_DEPTH", depth_s)
            .exec();
        eprintln!("visup: không exec `{}`: {err}", target_vis.display());
        ExitCode::from(127)
    }

    #[cfg(not(unix))]
    {
        match Command::new(target_vis)
            .args(args)
            .env("VISUP_RECURSION_DEPTH", depth_s)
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

/// Thực thi một binary vis với args, kế thừa stdio (dùng cho `visup run`).
pub fn chay_vis(target_vis: &Path, args: &[String], extra_depth: bool) -> ExitCode {
    let depth = doc_depth();
    let depth = if extra_depth {
        depth.saturating_add(1)
    } else {
        depth
    };
    if let Err(c) = kiem_chong_de_quy(target_vis, depth.saturating_sub(u32::from(extra_depth))) {
        return c;
    }
    thuc_thi(target_vis, args, &depth.to_string())
}
