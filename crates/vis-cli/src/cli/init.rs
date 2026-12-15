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

/// **ST-1141** — kiểm đích trước khi ghi: symlink (kể cả gãy) bị từ chối.
fn kiem_dich_symlink(p: &Path) -> Result<(), String> {
    match fs::symlink_metadata(p) {
        Ok(md) if md.file_type().is_symlink() => {
            Err(format!("`{}` là symlink — từ chối ghi xuyên", p.display()))
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("không kiểm được `{}`: {e}", p.display())),
    }
}

/// Trả `true` nếu đã tạo mới; `false` nếu tệp đã có (giữ nguyên). Không ghi xuyên symlink:
/// kiểm `symlink_metadata` rồi mở `create_new` (chốt cả khe race).
fn tao_tep_moi(p: &Path, noi_dung: &str) -> Result<bool, String> {
    use std::io::Write;
    match fs::symlink_metadata(p) {
        Ok(md) if md.file_type().is_symlink() => {
            return Err(format!("`{}` là symlink — từ chối ghi xuyên", p.display()));
        }
        Ok(_) => return Ok(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("không kiểm được `{}`: {e}", p.display())),
    }
    let mut f = match fs::OpenOptions::new().write(true).create_new(true).open(p) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            kiem_dich_symlink(p)?;
            return Ok(false);
        }
        Err(e) => return Err(format!("không ghi được `{}`: {e}", p.display())),
    };
    f.write_all(noi_dung.as_bytes())
        .map_err(|e| format!("không ghi được `{}`: {e}", p.display()))?;
    Ok(true)
}

pub(crate) fn ghi_gitignore(dir: &Path) -> Result<(), String> {
    let p = dir.join(".gitignore");
    tao_tep_moi(&p, ".vis/\n*.visb\n").map(|_| ())
}

fn init_tai(dir: &Path) -> Result<bool, String> {
    let name = ten_goi_tu_dir(dir);
    let toml_p = dir.join("vis.toml");
    let ignore_p = dir.join(".gitignore");
    // Kiểm cả hai đích trước khi ghi để lỗi symlink không để lại tệp dở dang.
    kiem_dich_symlink(&toml_p)?;
    kiem_dich_symlink(&ignore_p)?;
    let moi = tao_tep_moi(&toml_p, &noi_dung_vis_toml(&name, None, None))?;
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

#[cfg(test)]
mod tests_st1141 {
    use super::*;

    #[test]
    fn st1141_init_tu_choi_symlink_gay_va_giu_tep_thuong() {
        let goc = std::env::temp_dir().join(format!("vis-init-st1141-{}", std::process::id()));
        let _ = fs::remove_dir_all(&goc);
        let d = goc.join("proj");
        fs::create_dir_all(&d).unwrap();
        assert!(init_tai(&d).unwrap());
        assert!(d.join("vis.toml").is_file());
        assert!(d.join(".gitignore").is_file());
        fs::write(d.join("vis.toml"), "GIU").unwrap();
        assert!(!init_tai(&d).unwrap(), "vis.toml có sẵn không ghi đè");
        assert_eq!(fs::read_to_string(d.join("vis.toml")).unwrap(), "GIU");
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let d2 = goc.join("p2");
            fs::create_dir_all(&d2).unwrap();
            let victim = goc.join("victim.toml");
            symlink(&victim, d2.join("vis.toml")).unwrap();
            let e = init_tai(&d2).unwrap_err();
            assert!(e.contains("symlink"), "{e}");
            assert!(!victim.exists(), "không được tạo tệp đích ngoài");
            assert!(
                !d2.join(".gitignore").exists(),
                "lỗi trước khi ghi .gitignore"
            );

            let d3 = goc.join("p3");
            fs::create_dir_all(&d3).unwrap();
            let victim2 = goc.join("victim-ignore");
            symlink(&victim2, d3.join(".gitignore")).unwrap();
            let e = init_tai(&d3).unwrap_err();
            assert!(e.contains("symlink"), "{e}");
            assert!(!victim2.exists());
            assert!(
                !d3.join("vis.toml").exists(),
                "kiểm symlink trước khi ghi vis.toml"
            );
        }
        let _ = fs::remove_dir_all(&goc);
    }
}
