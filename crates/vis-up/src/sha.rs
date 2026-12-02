// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tính và kiểm tra SHA-256 (ADR-011).

use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;

/// Tính SHA-256 của tệp, trả về chuỗi hex thường 64 ký tự.
pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = std::fs::File::open(path)
        .map_err(|e| format!("visup: không đọc được `{}`: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f
            .read(&mut buf)
            .map_err(|e| format!("visup: lỗi đọc `{}`: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Ok(to_hex_lower(&digest))
}

fn to_hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn la_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Parse nội dung `SHA256SUMS`.
///
/// Chấp nhận định dạng Linux `<64-hex>  <name>` và MINGW `<64-hex> *<name>`.
/// Chặn tên tệp có `/`, `\`, `..`, rỗng.
pub fn parse_sha256sums(content: &str) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    for (i, raw) in content.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // "<hex>  <name>" hoặc "<hex> *<name>"
        let mut parts = line.splitn(2, char::is_whitespace);
        let hex = parts.next().unwrap_or("");
        let rest = parts.next().unwrap_or("").trim_start();
        let name = rest.strip_prefix('*').unwrap_or(rest);
        if !la_hex64(hex) {
            return Err(format!(
                "visup: SHA256SUMS dòng {}: hash không phải 64 hex",
                i + 1
            ));
        }
        if name.is_empty()
            || name.contains('\\')
            || name.contains("..")
            || name.contains(':')
            || name.starts_with('/')
            || name == "."
        {
            return Err(format!(
                "visup: SHA256SUMS dòng {}: tên tệp không an toàn `{name}`",
                i + 1
            ));
        }
        // Cho phép đường dẫn tương đối đơn giản (vd bin/vis.exe), cấm rỗng/.. / tuyệt đối.
        if name
            .split('/')
            .any(|seg| seg.is_empty() || seg == "." || seg == "..")
        {
            return Err(format!(
                "visup: SHA256SUMS dòng {}: tên tệp không an toàn `{name}`",
                i + 1
            ));
        }
        out.push((hex.to_ascii_lowercase(), name.to_string()));
    }
    Ok(out)
}

/// Kiểm tra toàn bộ tệp liệt kê trong `SHA256SUMS` tại `dir`.
///
/// Trả về danh sách tên tệp đã xác thực.
pub fn verify_dir_sums(dir: &Path) -> Result<Vec<String>, String> {
    let sums_path = dir.join("SHA256SUMS");
    let content = std::fs::read_to_string(&sums_path)
        .map_err(|e| format!("visup: không đọc được `{}`: {e}", sums_path.display()))?;
    let entries = parse_sha256sums(&content)?;
    if entries.is_empty() {
        return Err(format!(
            "visup: `{}` không có mục nào hợp lệ",
            sums_path.display()
        ));
    }
    let mut ok_names = Vec::new();
    for (want, name) in &entries {
        let p = dir.join(name);
        if !p.is_file() {
            return Err(format!(
                "visup: thiếu tệp `{name}` khi kiểm tra SHA256SUMS trong `{}`",
                dir.display()
            ));
        }
        let got = sha256_file(&p)?;
        if &got != want {
            return Err(format!(
                "visup: SHA-256 không khớp cho `{name}` trong `{}` (mong {want}, có {got})",
                dir.display()
            ));
        }
        ok_names.push(name.clone());
    }
    Ok(ok_names)
}
