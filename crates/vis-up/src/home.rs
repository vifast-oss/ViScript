// SPDX-License-Identifier: MIT OR Apache-2.0
//! Đường dẫn `$VISUP_HOME`, nhận diện host target và quy ước tên toolchain.

use std::path::{Path, PathBuf};

/// Trả về thư mục gốc của `visup`.
///
/// Ưu tiên `VISUP_HOME`; fallback `$HOME/.visup` (Unix) hoặc `%USERPROFILE%\.visup` (Windows).
pub fn visup_home() -> Result<PathBuf, String> {
    if let Some(v) = std::env::var_os("VISUP_HOME") {
        if !v.is_empty() {
            return Ok(PathBuf::from(v));
        }
    }
    let base = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .ok_or_else(|| "visup: không xác định được thư mục HOME/USERPROFILE".to_string())?;
    Ok(PathBuf::from(base).join(".visup"))
}

/// Phần mở rộng nhị phân theo nền tảng (`.exe` trên Windows).
pub fn bin_ext() -> &'static str {
    if cfg!(windows) {
        ".exe"
    } else {
        ""
    }
}

/// Tên nhị phân `vis` theo nền tảng.
pub fn vis_bin_name() -> String {
    format!("vis{}", bin_ext())
}

/// Tên nhị phân `visup` theo nền tảng.
pub fn visup_bin_name() -> String {
    format!("visup{}", bin_ext())
}

/// Ánh xạ `(OS, ARCH)` hiện tại sang target triple chuẩn.
pub fn host_target() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-gnu",
        ("linux", "aarch64") => "aarch64-unknown-linux-gnu",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("windows", "x86_64") => "x86_64-pc-windows-msvc",
        ("windows", "aarch64") => "aarch64-pc-windows-msvc",
        ("linux", "x86") => "i686-unknown-linux-gnu",
        _ => "unknown-unknown-unknown",
    }
}

/// Kiểm tra spec toolchain hợp lệ, chống path traversal.
///
/// Cho phép `[A-Za-z0-9._+-]`, cấm `/`, `\`, `..`, rỗng.
pub fn kiem_spec(spec: &str) -> Result<(), String> {
    if spec.is_empty() {
        return Err("visup: spec toolchain rỗng".to_string());
    }
    if spec == "." || spec == ".." || spec.contains("..") {
        return Err(format!(
            "visup: spec không hợp lệ (path traversal): `{spec}`"
        ));
    }
    if spec.contains('/') || spec.contains('\\') {
        return Err(format!(
            "visup: spec không hợp lệ (chứa dấu phân cách): `{spec}`"
        ));
    }
    let ok = spec
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '-'));
    if !ok {
        return Err(format!("visup: spec chứa ký tự không hợp lệ: `{spec}`"));
    }
    Ok(())
}

/// Tên thư mục toolchain: `<spec>-<target>`.
pub fn ten_thu_muc_toolchain(spec: &str, target: &str) -> Result<String, String> {
    kiem_spec(spec)?;
    Ok(format!("{spec}-{target}"))
}

/// Đường dẫn `<home>/toolchains/<spec>-<target>`.
pub fn duong_dan_toolchain(home: &Path, spec: &str, target: &str) -> Result<PathBuf, String> {
    Ok(home
        .join("toolchains")
        .join(ten_thu_muc_toolchain(spec, target)?))
}

/// Đường dẫn binary `vis` trong một toolchain đã cài.
pub fn vis_trong_toolchain(home: &Path, spec: &str, target: &str) -> Result<PathBuf, String> {
    Ok(duong_dan_toolchain(home, spec, target)?
        .join("bin")
        .join(vis_bin_name()))
}

/// Tạo thư mục (và cha) nếu chưa có.
pub fn dam_bao_thu_muc(p: &Path) -> Result<(), String> {
    std::fs::create_dir_all(p).map_err(|e| format!("visup: không tạo được `{}`: {e}", p.display()))
}
