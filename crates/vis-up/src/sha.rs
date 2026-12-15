// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tính và kiểm tra SHA-256 (ADR-011).

use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;

/// Tính SHA-256 của tệp, trả về chuỗi hex thường 64 ký tự.
pub fn sha256_file(path: &Path) -> Result<String, String> {
    // **ST-1124**: mở O_NONBLOCK + chỉ nhận tệp thường trên handle (chặn FIFO/thiết bị).
    let mut f = crate::archive::mo_tep_thuong(path)
        .map_err(|e| format!("visup: không đọc được `{}`: {e}", path.display()))?;
    let md = f
        .metadata()
        .map_err(|e| format!("visup: không đọc được `{}`: {e}", path.display()))?;
    if !md.file_type().is_file() {
        return Err(format!("visup: `{}` không phải tệp thường", path.display()));
    }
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

pub(crate) fn la_hex64(s: &str) -> bool {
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
        // Cho phép đường dẫn tương đối đơn giản (vd bin/vis.exe), cấm rỗng/.. / tuyệt đối
        // và segment nguy hiểm trên Windows (đuôi space/chấm, tên thiết bị).
        if name.split('/').any(|seg| {
            if seg.is_empty() || seg == "." || seg == ".." {
                return true;
            }
            if seg.ends_with(' ') || seg.ends_with('.') {
                return true;
            }
            let stem = seg
                .split('.')
                .next()
                .unwrap_or("")
                .trim_end()
                .to_ascii_uppercase();
            if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") {
                return true;
            }
            let b = stem.as_bytes();
            b.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && b[3].is_ascii_digit()
        }) {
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
    // **ST-1054**: trần 1 MiB + chỉ tệp thường (SHA256SUMS thật chỉ vài KB).
    let content = crate::archive::doc_chuoi_co_tran(&sums_path, 1024 * 1024)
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

#[cfg(test)]
mod tests {
    use super::parse_sha256sums;

    #[test]
    fn tu_choi_ten_windows_nguy_hiem() {
        let h = "a".repeat(64);
        for ten in [
            ".. /x",
            "a/foo.",
            "CON",
            "nul.txt",
            "bin/COM1.exe",
            "a/LPT9",
        ] {
            let s = format!("{h}  {ten}\n");
            assert!(parse_sha256sums(&s).is_err(), "phải từ chối {ten:?}");
        }
        let ok = format!("{h}  bin/vis.exe\n");
        assert!(parse_sha256sums(&ok).is_ok());
    }
    #[test]
    fn st1054_verify_dir_sums_tu_choi_qua_tran() {
        let d = std::env::temp_dir().join(format!("visup-st1054-sums-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("SHA256SUMS");
        let f = std::fs::File::create(&p).unwrap();
        f.set_len(1024 * 1024 + 1).unwrap();
        drop(f);
        let e = super::verify_dir_sums(&d).unwrap_err();
        assert!(e.contains("vượt quá"), "{e}");
        #[cfg(unix)]
        {
            let fifo = d.join("fifo");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            let e2 = super::sha256_file(&fifo).unwrap_err();
            assert!(e2.contains("tệp thường"), "{e2}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
