// SPDX-License-Identifier: MIT OR Apache-2.0
//! Đọc/ghi `settings.toml` tối giản cho `visup` (không phụ thuộc crate TOML).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// **ST-1019** — trần kích thước settings.toml.
const TRAN_SETTINGS_BYTES: u64 = 64 * 1024;

/// Cấu hình `~/.vis/settings.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// Toolchain mặc định.
    pub default_toolchain: Option<String>,
    /// Máy chủ phân phối (Pha 2 dùng; Pha 1 lưu/đọc được).
    pub dist_server: Option<String>,
    /// Registry gói mặc định cho dự án (tuỳ chọn).
    pub default_registry: Option<String>,
    /// Tự tải toolchain khi proxy `vis` gặp `vis.toml [toolchain]` chưa cài.
    pub auto_install: bool,
    /// Ghi đè theo thư mục: đường dẫn chuẩn -> spec.
    pub overrides: BTreeMap<String, String>,
}

impl Settings {
    /// Đọc settings từ tệp. Nếu tệp không tồn tại, trả về mặc định.
    /// **ST-1019**: chỉ nhận tệp thường (không symlink) và tối đa 64 KiB.
    pub fn load(path: &Path) -> Result<Self, String> {
        use std::io::Read;
        let md = match std::fs::symlink_metadata(path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("visup: không đọc được `{}`: {e}", path.display())),
        };
        if !md.file_type().is_file() {
            return Err(format!("visup: `{}` không phải tệp thường", path.display()));
        }
        if md.len() > TRAN_SETTINGS_BYTES {
            return Err(format!(
                "visup: `{}` vượt trần {} byte",
                path.display(),
                TRAN_SETTINGS_BYTES
            ));
        }
        let mut f = crate::archive::mo_tep_thuong(path)
            .map_err(|e| format!("visup: không đọc được `{}`: {e}", path.display()))?;
        let md2 = f
            .metadata()
            .map_err(|e| format!("visup: không đọc được `{}`: {e}", path.display()))?;
        if !md2.file_type().is_file() {
            return Err(format!("visup: `{}` không phải tệp thường", path.display()));
        }
        if md2.len() > TRAN_SETTINGS_BYTES {
            return Err(format!(
                "visup: `{}` vượt trần {} byte",
                path.display(),
                TRAN_SETTINGS_BYTES
            ));
        }
        let mut content = String::new();
        let han = f
            .by_ref()
            .take(TRAN_SETTINGS_BYTES + 1)
            .read_to_string(&mut content)
            .map_err(|e| format!("visup: không đọc được `{}`: {e}", path.display()))?;
        if han as u64 > TRAN_SETTINGS_BYTES {
            return Err(format!(
                "visup: `{}` vượt trần {} byte",
                path.display(),
                TRAN_SETTINGS_BYTES
            ));
        }
        parse_settings(&content)
    }

    /// Ghi settings nguyên tử.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("visup: không tạo được `{}`: {e}", parent.display()))?;
        }
        let dir = path.parent().unwrap_or_else(|| Path::new("."));
        let content = self.to_toml();
        let tmp = ghi_tmp_create_new(dir, "settings.toml", content.as_bytes(), 0o666)?;
        atomic_rename(&tmp, path)
    }

    /// Serialize ra TOML tối giản.
    pub fn to_toml(&self) -> String {
        let mut out = String::new();
        if let Some(v) = &self.default_toolchain {
            out.push_str(&format!("default_toolchain = {}\n", quote_toml(v)));
        }
        if let Some(v) = &self.dist_server {
            out.push_str(&format!("dist_server = {}\n", quote_toml(v)));
        }
        if let Some(v) = &self.default_registry {
            out.push_str(&format!("default_registry = {}\n", quote_toml(v)));
        }
        if self.auto_install {
            out.push_str("auto_install = true\n");
        }
        if !self.overrides.is_empty() {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str("[overrides]\n");
            for (k, v) in &self.overrides {
                out.push_str(&format!("{} = {}\n", quote_toml(k), quote_toml(v)));
            }
        }
        out
    }
}

/// Đường dẫn tệp settings trong home.
pub fn settings_path(home: &Path) -> PathBuf {
    home.join("settings.toml")
}

/// **ST-939** — ghi `data` vào tệp tmp **mới toanh** (`create_new`, không bao giờ theo
/// symlink trồng trước) trong `dir`, sync trước khi trả đường dẫn để caller rename.
/// Thử tối đa 8 tên `.{ten}.tmp-{pid}-{nano}-{thu}`; `mode` chỉ áp lúc mở trên Unix.
pub(crate) fn ghi_tmp_create_new(
    dir: &Path,
    ten: &str,
    data: &[u8],
    mode: u32,
) -> Result<PathBuf, String> {
    use std::io::Write;
    #[cfg(not(unix))]
    let _ = mode;
    let nano = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for thu in 0..8u32 {
        let cand = dir.join(format!(".{ten}.tmp-{}-{nano}-{thu}", std::process::id()));
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(mode);
        }
        match opts.open(&cand) {
            Ok(mut f) => {
                let kq = f.write_all(data).and_then(|_| f.sync_all());
                drop(f);
                return match kq {
                    Ok(()) => Ok(cand),
                    Err(e) => {
                        let _ = std::fs::remove_file(&cand);
                        Err(format!("visup: không ghi được `{}`: {e}", cand.display()))
                    }
                };
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("visup: không tạo được `{}`: {e}", cand.display())),
        }
    }
    Err(format!(
        "visup: không tạo được tệp tạm cho `{ten}` sau 8 lần"
    ))
}

fn quote_toml(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// **ST-1140** — cắt `# comment` ngoài chuỗi; `#` chỉ mở comment khi đứng đầu dòng,
/// sau khoảng trắng, hoặc ngay sau dấu nháy đóng (giữ `#fragment` của giá trị trần).
fn cat_comment_ngoai_chuoi(s: &str) -> &str {
    let b = s.as_bytes();
    let mut i = 0;
    let mut trong_nhay = 0u8;
    while i < b.len() {
        let c = b[i];
        if trong_nhay == 0 {
            if c == b'"' || c == b'\'' {
                trong_nhay = c;
            } else if c == b'#'
                && (i == 0
                    || b[i - 1].is_ascii_whitespace()
                    || matches!(b[i - 1], b'"' | b'\'' | b']'))
            {
                return &s[..i];
            }
        } else if trong_nhay == b'"' && c == b'\\' {
            i += 2;
            continue;
        } else if c == trong_nhay {
            trong_nhay = 0;
        }
        i += 1;
    }
    s
}

fn unquote_toml(s: &str) -> Result<String, String> {
    let s = s.trim();
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        let inner = &s[1..s.len() - 1];
        let mut out = String::new();
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('\\') => out.push('\\'),
                    Some('"') => out.push('"'),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some(k @ ('u' | 'U')) => {
                        let n = if k == 'u' { 4 } else { 8 };
                        let mut hex = String::with_capacity(n);
                        for _ in 0..n {
                            let Some(h) = chars.next() else {
                                return Err(format!("chuỗi TOML: escape `\\{k}` thiếu chữ số hex"));
                            };
                            hex.push(h);
                        }
                        if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                            return Err(format!("chuỗi TOML: escape `\\{k}{hex}` không hợp lệ"));
                        }
                        let v = u32::from_str_radix(&hex, 16)
                            .map_err(|_| format!("chuỗi TOML: escape `\\{k}{hex}` không hợp lệ"))?;
                        let Some(ch) = char::from_u32(v) else {
                            return Err(format!(
                                "chuỗi TOML: escape `\\{k}{hex}` không phải scalar Unicode"
                            ));
                        };
                        out.push(ch);
                    }
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => out.push('\\'),
                }
            } else {
                out.push(c);
            }
        }
        Ok(out)
    } else if s.len() >= 2 && s.starts_with('\'') && s.ends_with('\'') {
        Ok(s[1..s.len() - 1].to_string())
    } else {
        Ok(s.to_string())
    }
}

/// **ST-1161** — tách `key = value` tại `=` ngoài chuỗi (khoá `[overrides]` được quote có thể
/// chứa `=` như `/tmp/dir=eq`).
fn tach_key_value(line: &str) -> Option<(&str, &str)> {
    let b = line.as_bytes();
    let mut trong_nhay = 0u8;
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if trong_nhay == 0 {
            if c == b'=' {
                return Some((&line[..i], &line[i + 1..]));
            }
            if c == b'"' || c == b'\'' {
                trong_nhay = c;
            }
        } else if trong_nhay == b'"' && c == b'\\' {
            i += 2;
            continue;
        } else if c == trong_nhay {
            trong_nhay = 0;
        }
        i += 1;
    }
    None
}

fn parse_settings(content: &str) -> Result<Settings, String> {
    let mut st = Settings::default();
    let mut in_overrides = false;
    for (i, raw) in content.lines().enumerate() {
        let raw_trim = raw.trim();
        if raw_trim.is_empty() || raw_trim.starts_with('#') {
            continue;
        }
        // **ST-1148**: cắt comment ở cấp dòng để nhận cả `[overrides] # chú thích`.
        let line = cat_comment_ngoai_chuoi(raw_trim).trim();
        if line.is_empty() {
            continue;
        }
        if line == "[overrides]" {
            in_overrides = true;
            continue;
        }
        if line.starts_with('[') {
            in_overrides = false;
            continue;
        }
        let Some((k, v)) = tach_key_value(line) else {
            return Err(format!(
                "visup: settings.toml dòng {}: cú pháp không hợp lệ",
                i + 1
            ));
        };
        let key = k.trim().trim_matches('"');
        let v_raw = v.trim();
        let val =
            unquote_toml(v_raw).map_err(|e| format!("visup: settings.toml dòng {}: {e}", i + 1))?;
        if in_overrides {
            let raw_key = k.trim();
            // **ST-1146**: lỗi escape trong khoá `[overrides]` cũng nêu số dòng.
            let real_key = unquote_toml(raw_key)
                .map_err(|e| format!("visup: settings.toml dòng {}: {e}", i + 1))?;
            st.overrides.insert(real_key, val);
        } else {
            match key {
                "default_toolchain" => st.default_toolchain = Some(val),
                "dist_server" => st.dist_server = Some(val),
                "default_registry" => {
                    if !val.is_empty() {
                        st.default_registry = Some(val)
                    }
                }
                "auto_install" => {
                    st.auto_install = matches!(val.as_str(), "true" | "1" | "yes" | "on")
                }
                _ => {} // bỏ qua khoá lạ để tương lai mở rộng
            }
        }
    }
    Ok(st)
}

/// **ST-1019** — fsync thư mục cha best-effort sau rename/copy (bền tên qua mất điện).
fn dong_bo_cha(dst: &Path) {
    if let Some(dir) = dst.parent().filter(|p| !p.as_os_str().is_empty()) {
        if let Ok(d) = std::fs::File::open(dir) {
            let _ = d.sync_all();
        }
    }
}

fn atomic_rename(tmp: &Path, dst: &Path) -> Result<(), String> {
    // A2 (ST-403d): thử rename trước (Unix nguyên tử, không tạo cửa sổ mất tệp).
    if std::fs::rename(tmp, dst).is_ok() {
        dong_bo_cha(dst);
        return Ok(());
    }
    // Windows: rename có thể thất bại nếu đích tồn tại.
    if dst.exists() {
        let _ = std::fs::remove_file(dst);
    }
    match std::fs::rename(tmp, dst) {
        Ok(()) => {
            dong_bo_cha(dst);
            Ok(())
        }
        Err(e) => {
            // Fallback: copy + sync + remove tmp
            std::fs::copy(tmp, dst).map_err(|e2| {
                format!(
                    "visup: không đổi tên `{}` -> `{}`: {e}; copy fallback: {e2}",
                    tmp.display(),
                    dst.display()
                )
            })?;
            if let Ok(f) = std::fs::File::open(dst) {
                let _ = f.sync_all();
            }
            dong_bo_cha(dst);
            let _ = std::fs::remove_file(tmp);
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_round_trip_va_khong_ghi_symlink_tmp_cu() {
        let d = std::env::temp_dir().join(format!("visup-settings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let path = d.join("settings.toml");
        let st = Settings {
            default_toolchain: Some("stable".into()),
            ..Default::default()
        };
        st.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), st);

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let victim = d.join("victim.txt");
            std::fs::write(&victim, b"VICTIM").unwrap();
            let old_tmp = d.join(format!("settings.toml.tmp.{}", std::process::id()));
            let _ = std::fs::remove_file(&old_tmp);
            symlink(&victim, &old_tmp).unwrap();
            let st2 = Settings {
                default_toolchain: Some("beta".into()),
                ..Default::default()
            };
            st2.save(&path).unwrap();
            assert_eq!(std::fs::read(&victim).unwrap(), b"VICTIM");
            assert_eq!(Settings::load(&path).unwrap(), st2);

            let p = ghi_tmp_create_new(&d, "x", b"abc", 0o755).unwrap();
            let m = std::fs::symlink_metadata(&p).unwrap();
            assert!(m.file_type().is_file() && !m.file_type().is_symlink());
            assert_eq!(std::fs::read(&p).unwrap(), b"abc");
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(m.permissions().mode() & 0o777, 0o755);
            let _ = std::fs::remove_file(&p);
        }
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn st1140_settings_comment_va_escape_unicode() {
        let st = parse_settings(
            "default_toolchain = \"stable\" # ghi chu dung\n\
             dist_server = \"https://a/b#frag\" # c\n\
             auto_install = true # b\n\
             [overrides]\n\
             \"pkg#1\" = \"1.0\" # x\n",
        )
        .unwrap();
        assert_eq!(st.default_toolchain.as_deref(), Some("stable"));
        assert_eq!(st.dist_server.as_deref(), Some("https://a/b#frag"));
        assert!(st.auto_install);
        assert_eq!(st.overrides.get("pkg#1").map(String::as_str), Some("1.0"));
        let bare = parse_settings("dist_server = http://a/b#frag\n").unwrap();
        assert_eq!(bare.dist_server.as_deref(), Some("http://a/b#frag"));
        let space = parse_settings("default_toolchain = \"stable\"#c\n").unwrap();
        assert_eq!(space.default_toolchain.as_deref(), Some("stable"));
        for bad in [
            "default_toolchain = \"1.0.\\uD800\"\n",
            "default_toolchain = \"\\uZZZZ\"\n",
            "default_toolchain = \"\\u12\"\n",
            "default_toolchain = \"\\U00110000\"\n",
            "default_toolchain = \"\\U0001F60\"\n",
        ] {
            let e = parse_settings(bad).unwrap_err();
            assert!(e.contains("dòng 1"), "{bad:?}: {e}");
        }
        let ok = parse_settings("default_toolchain = \"\\U0001F600\"\n").unwrap();
        assert_eq!(ok.default_toolchain.as_deref(), Some("😀"));
        let e = parse_settings("[overrides]\n\"a\\uD800\" = \"1\"\n").unwrap_err();
        assert!(e.contains("dòng 2"), "{e}");
        let st = parse_settings("[overrides] # ghi chu\n\"a\" = \"1\" # x\n").unwrap();
        assert_eq!(st.overrides.get("a").map(String::as_str), Some("1"));
        let st = parse_settings("[overrides]#c\n\"b\" = \"2\"\n").unwrap();
        assert_eq!(st.overrides.get("b").map(String::as_str), Some("2"));
        // **ST-1161**: `=` trong khoá quote không bị cắt sai; escape `\"` vẫn quét đúng.
        let st = parse_settings("[overrides]\n\"/tmp/a=b\" = \"stable\"\n").unwrap();
        assert_eq!(
            st.overrides.get("/tmp/a=b").map(String::as_str),
            Some("stable")
        );
        let st = parse_settings("[overrides]\n\"a\\\"b=c#d\" = \"v\"\n").unwrap();
        assert_eq!(st.overrides.get("a\"b=c#d").map(String::as_str), Some("v"));
        let st = parse_settings("default_toolchain = \"x=y\"\n").unwrap();
        assert_eq!(st.default_toolchain.as_deref(), Some("x=y"));
    }

    #[test]
    fn st1019_load_chan_qua_tran_va_symlink() {
        let d = std::env::temp_dir().join(format!("visup-st1019-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("lon.toml");
        std::fs::write(&p, "x".repeat((TRAN_SETTINGS_BYTES as usize) + 1)).unwrap();
        let e = Settings::load(&p).unwrap_err();
        assert!(e.contains("vượt trần"), "{e}");
        let ok = d.join("ok.toml");
        std::fs::write(&ok, "auto_install = true\n").unwrap();
        assert!(Settings::load(&ok).unwrap().auto_install);
        #[cfg(unix)]
        {
            let link = d.join("link.toml");
            std::os::unix::fs::symlink(&ok, &link).unwrap();
            assert!(Settings::load(&link).is_err(), "symlink phải bị từ chối");
            let fifo = d.join("fifo.toml");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            let e = Settings::load(&fifo).unwrap_err();
            assert!(e.contains("tệp thường"), "{e}");
        }
        let st = Settings::default();
        // Ghi đè nhiều lần không để sót tmp.
        let sp = d.join("settings.toml");
        st.save(&sp).unwrap();
        st.save(&sp).unwrap();
        let sot: Vec<_> = std::fs::read_dir(&d)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
            .collect();
        assert!(sot.is_empty(), "không được sót tệp tmp: {sot:?}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
