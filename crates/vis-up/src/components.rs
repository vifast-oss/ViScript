// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-405c (ADR-011 Pha 3)** — quản lý thành phần mở rộng cho toolchain visup.

#![forbid(unsafe_code)]

use crate::{home, resolve, sha};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const THANH_PHAN: &[&str] = &["wasm-runtime", "vscode-ext"];

fn la_ten_hop_le(name: &str) -> bool {
    THANH_PHAN.contains(&name)
}

fn toolchain_dir(home: &Path, spec: Option<&str>) -> Result<(String, PathBuf), String> {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let spec = if let Some(s) = spec {
        resolve::giai_kenh(home, s)?
    } else {
        resolve::giai_quyet_khong_plus(home, &cwd)?.spec
    };
    let target = home::host_target();
    let dir = home::duong_dan_toolchain(home, &spec, target)?;
    if !dir.exists() {
        return Err(format!(
            "visup: toolchain `{spec}` ({target}) chưa được cài"
        ));
    }
    Ok((spec, dir))
}

pub fn cmd_component(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("visup: dùng `visup component list|add|remove ...`");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "list" => cmd_list(&args[1..]),
        "add" => cmd_add(&args[1..]),
        "remove" => cmd_remove(&args[1..]),
        other => {
            eprintln!("visup: component lệnh không hỗ trợ `{other}`");
            ExitCode::from(2)
        }
    }
}

fn cmd_list(args: &[String]) -> ExitCode {
    let mut spec: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--toolchain" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --toolchain thiếu <spec>");
                    return ExitCode::from(2);
                }
                spec = Some(args[i].clone());
            }
            s => {
                eprintln!("visup: tham số không hỗ trợ `{s}`");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let home = match home::vis_home() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let (spec, dir) = match toolchain_dir(&home, spec.as_deref()) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    println!("toolchain: {spec}");
    for &name in THANH_PHAN {
        let p = dir.join("components").join(name);
        let sums = p.join("SHA256SUMS");
        let status = if p.is_dir() && sums.is_file() {
            "installed"
        } else {
            "available"
        };
        println!("{name}\t{status}");
    }
    ExitCode::SUCCESS
}

fn cmd_add(args: &[String]) -> ExitCode {
    let mut name: Option<String> = None;
    let mut from_file: Option<PathBuf> = None;
    let mut sha256_want: Option<String> = None;
    let mut spec: Option<String> = None;
    let mut force = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--from-file" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --from-file thiếu đường dẫn");
                    return ExitCode::from(2);
                }
                from_file = Some(PathBuf::from(&args[i]));
            }
            "--sha256" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --sha256 thiếu giá trị");
                    return ExitCode::from(2);
                }
                sha256_want = Some(args[i].clone());
            }
            "--toolchain" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --toolchain thiếu <spec>");
                    return ExitCode::from(2);
                }
                spec = Some(args[i].clone());
            }
            "--force" => force = true,
            s if s.starts_with('-') => {
                eprintln!("visup: cờ không hỗ trợ `{s}`");
                return ExitCode::from(2);
            }
            s => {
                if name.is_none() {
                    name = Some(s.to_string());
                } else {
                    eprintln!("visup: tham số thừa `{s}`");
                    return ExitCode::from(2);
                }
            }
        }
        i += 1;
    }
    let Some(name) = name else {
        eprintln!("visup: thiếu <name> cho component add");
        return ExitCode::from(2);
    };
    if !la_ten_hop_le(&name) {
        eprintln!("visup: thành phần không hỗ trợ `{name}` (chỉ wasm-runtime, vscode-ext)");
        return ExitCode::from(2);
    }
    let Some(from_file) = from_file else {
        eprintln!("visup: cần --from-file <path>");
        return ExitCode::from(2);
    };
    if !from_file.is_file() {
        eprintln!("visup: không tìm thấy tệp `{}`", from_file.display());
        return ExitCode::from(1);
    }
    let home = match home::vis_home() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let (spec, dir) = match toolchain_dir(&home, spec.as_deref()) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let comp_dir = dir.join("components").join(&name);
    if comp_dir.exists() && !force {
        eprintln!("visup: component `{name}` đã cài trong `{spec}`; dùng --force để cài lại");
        return ExitCode::from(1);
    }
    let got_sha = match sha::sha256_file(&from_file) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    if let Some(want) = sha256_want {
        if !got_sha.eq_ignore_ascii_case(want.trim()) {
            eprintln!(
                "visup: SHA-256 component không khớp (mong {}, có {got_sha})",
                want.trim()
            );
            return ExitCode::from(1);
        }
    }
    if comp_dir.exists() {
        let _ = std::fs::remove_dir_all(&comp_dir);
    }
    if let Err(e) = std::fs::create_dir_all(&comp_dir) {
        eprintln!("visup: không tạo `{}`: {e}", comp_dir.display());
        return ExitCode::from(1);
    }
    let base = from_file
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("component.bin");
    let dst = comp_dir.join(base);
    if let Err(e) = std::fs::copy(&from_file, &dst) {
        eprintln!("visup: không sao chép: {e}");
        return ExitCode::from(1);
    }
    let sums = format!("{got_sha}  {base}\n");
    if let Err(e) = std::fs::write(comp_dir.join("SHA256SUMS"), sums) {
        eprintln!("visup: không ghi SHA256SUMS: {e}");
        return ExitCode::from(1);
    }
    let meta = format!("name={name}\nspec={spec}\nfile={base}\nsha256={got_sha}\n");
    let _ = std::fs::write(comp_dir.join("component.meta"), meta);
    println!("visup: đã cài component {name} vào {spec}");
    ExitCode::SUCCESS
}

fn cmd_remove(args: &[String]) -> ExitCode {
    let mut name: Option<String> = None;
    let mut spec: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--toolchain" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("visup: --toolchain thiếu <spec>");
                    return ExitCode::from(2);
                }
                spec = Some(args[i].clone());
            }
            s if s.starts_with('-') => {
                eprintln!("visup: cờ không hỗ trợ `{s}`");
                return ExitCode::from(2);
            }
            s => {
                if name.is_none() {
                    name = Some(s.to_string());
                } else {
                    eprintln!("visup: tham số thừa `{s}`");
                    return ExitCode::from(2);
                }
            }
        }
        i += 1;
    }
    let Some(name) = name else {
        eprintln!("visup: thiếu <name> cho component remove");
        return ExitCode::from(2);
    };
    if !la_ten_hop_le(&name) {
        eprintln!("visup: thành phần không hỗ trợ `{name}`");
        return ExitCode::from(2);
    }
    let home = match home::vis_home() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let (spec, dir) = match toolchain_dir(&home, spec.as_deref()) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let comp_dir = dir.join("components").join(&name);
    if !comp_dir.exists() {
        eprintln!("visup: component `{name}` chưa cài trong `{spec}`");
        return ExitCode::from(1);
    }
    if let Err(e) = std::fs::remove_dir_all(&comp_dir) {
        eprintln!("visup: không xoá `{}`: {e}", comp_dir.display());
        return ExitCode::from(1);
    }
    println!("visup: đã gỡ component {name} khỏi {spec}");
    ExitCode::SUCCESS
}

/// **ST-1085** — lấy dòng đầu `--version` của toolchain, đọc tối đa 4 KiB rồi dừng con
/// (tránh nạp vô hạn output lạ; vẫn giữ dạng `vis x.y.z` bình thường).
pub(crate) fn doc_phien_ban(p: &std::path::Path) -> Option<String> {
    use std::io::Read;
    let mut con = std::process::Command::new(p)
        .arg("--version")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let mut raw = Vec::new();
    if let Some(mut out) = con.stdout.take() {
        let _ = out.by_ref().take(4096).read_to_end(&mut raw);
    }
    let _ = con.kill();
    let _ = con.wait();
    let s = String::from_utf8_lossy(&raw);
    let dong = s.lines().next().unwrap_or("").trim();
    (!dong.is_empty()).then(|| dong.to_string())
}
