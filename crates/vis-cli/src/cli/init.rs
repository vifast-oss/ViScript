// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.5)** — `vis init [--lib|--bin]`: khởi tạo `vis.toml` + `.gitignore`
//! tại thư mục hiện tại, không ghi đè mã nguồn.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use vis_pkg::pkg::vis_toml::la_ten_hop_le;

/// Tên gói chuẩn hoá từ tên thư mục: `[a-z][a-z0-9_-]*`, 1..=64, không `std`/`pkg`.
pub(crate) fn ten_goi_tu_dir(dir: &Path) -> String {
    let raw = dir
        .file_name()
        .and_then(|s| s.to_str())
        .or_else(|| dir.to_str())
        .unwrap_or("my-app");
    let mut s = String::new();
    for c in raw.chars() {
        let c = c.to_ascii_lowercase();
        if s.is_empty() {
            if c.is_ascii_lowercase() {
                s.push(c);
            }
        } else if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-' {
            s.push(c);
        } else if !s.ends_with('-') {
            s.push('-');
        }
    }
    if s.is_empty() {
        s.push_str("my-app");
    } else if !s.as_bytes()[0].is_ascii_lowercase() {
        s.insert_str(0, "app-");
    }
    s.truncate(64);
    while s.ends_with('-') || s.ends_with('_') {
        s.pop();
    }
    if !la_ten_hop_le(&s) {
        format!("app-{}", &s[..s.len().min(58)])
    } else {
        s
    }
}

/// Nội dung `vis.toml` sinh bởi `vis init`/`vis new`.
pub(crate) fn noi_dung_vis_toml(name: &str, entry: Option<&str>, template: Option<&str>) -> String {
    let mut s = String::new();
    s.push_str("[package]\n");
    s.push_str(&format!("name = \"{name}\"\n"));
    s.push_str("version = \"0.1.0\"\n");
    if let Some(e) = entry {
        s.push_str(&format!("entry = \"{e}\"\n"));
    }
    s.push_str("license = \"MIT OR Apache-2.0\"\n");
    s.push_str(&format!(
        "description = \"Dự án ViScript mẫu{}\"\n",
        template.map(|t| format!(" ({t})")).unwrap_or_default()
    ));
    s.push_str("include = [\"src/**\", \"tests/**\", \"README.md\"]\n");
    s.push_str("\n[toolchain]\nvis = \"stable\"\n");
    s.push_str("\n[dependencies]\n");
    s.push_str("\n[dev-dependencies]\n");
    s.push_str("\n[diagnostics]\nlang = \"vi\"\n");
    s
}

pub(crate) fn ghi_gitignore(dir: &Path) -> Result<(), String> {
    let p = dir.join(".gitignore");
    if !p.exists() {
        fs::write(&p, ".vis/\n*.visb\n")
            .map_err(|e| format!("không ghi được `{}`: {e}", p.display()))?;
    }
    Ok(())
}

fn init_tai(dir: &Path) -> Result<bool, String> {
    let name = ten_goi_tu_dir(dir);
    let toml_p = dir.join("vis.toml");
    let moi = if toml_p.exists() {
        false
    } else {
        fs::write(&toml_p, noi_dung_vis_toml(&name, None, None))
            .map_err(|e| format!("không ghi được `{}`: {e}", toml_p.display()))?;
        true
    };
    ghi_gitignore(dir)?;
    Ok(moi)
}

fn usage_text() -> &'static str {
    "dùng: vis init [--lib|--bin]"
}

pub(crate) fn usage_ok() -> ExitCode {
    println!("{}", usage_text());
    ExitCode::SUCCESS
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    let mut lib = false;
    let mut bin = false;
    for a in args {
        match a.as_str() {
            "--lib" => lib = true,
            "--bin" => bin = true,
            "-h" | "--help" => return usage_ok(),
            khac => {
                eprintln!("vis init: không hỗ trợ `{khac}` — dùng: vis init [--lib|--bin]");
                return ExitCode::from(2);
            }
        }
    }
    if lib && bin {
        eprintln!("vis init: `--lib` và `--bin` không đi cùng nhau");
        return ExitCode::from(2);
    }
    let cwd = match std::env::current_dir() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("vis init: không lấy được thư mục hiện tại: {e}");
            return ExitCode::from(2);
        }
    };
    match init_tai(&cwd) {
        Ok(moi) => {
            if moi {
                println!("đã khởi tạo vis.toml trong `{}`", cwd.display());
            } else {
                println!("đã có vis.toml trong `{}` — giữ nguyên", cwd.display());
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("vis init: {e}");
            ExitCode::from(2)
        }
    }
}
