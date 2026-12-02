// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-403b** — phân giải toolchain theo 5 bậc ưu tiên (ADR-011 §2.2).

use crate::{home, settings};
use std::path::{Path, PathBuf};

/// Nguồn quyết định toolchain đang hoạt động.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NguonChon {
    /// Tham số `+<spec>` trên dòng lệnh.
    PlusArg,
    /// Biến môi trường `VIS_TOOLCHAIN`.
    Env,
    /// Ghi đè theo thư mục trong `settings.toml`.
    Override(PathBuf),
    /// Tệp `vis-toolchain.toml` trong dự án.
    ToolchainFile(PathBuf),
    /// Tệp `.vis-version` trong dự án.
    VersionFile(PathBuf),
    /// `default_toolchain` trong `settings.toml`.
    Default,
}

/// Kết quả phân giải toolchain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KetQuaChon {
    /// Đặc tả phiên bản/kênh đã phân giải.
    pub spec: String,
    /// Nguồn quyết định.
    pub nguon: NguonChon,
    /// Thư mục toolchain.
    pub thu_muc: PathBuf,
    /// Đường dẫn binary `vis` đích.
    pub vis_bin: PathBuf,
}

/// Tách `+<spec>` ở đầu args (nếu có). Trả về (spec, args còn lại).
pub fn tach_plus_spec(args: &[String]) -> (Option<String>, Vec<String>) {
    if let Some(first) = args.first() {
        if let Some(spec) = first.strip_prefix('+') {
            if !spec.is_empty() {
                return (Some(spec.to_string()), args[1..].to_vec());
            }
        }
    }
    (None, args.to_vec())
}

/// Phân giải toolchain theo 5 bậc ưu tiên.
///
/// `args` là các đối số sau tên chương trình (có thể chứa `+<spec>`).
pub fn giai_quyet(home: &Path, cwd: &Path, args: &[String]) -> Result<KetQuaChon, String> {
    let (plus, _) = tach_plus_spec(args);
    let st = settings::Settings::load(&settings::settings_path(home))?;

    // Bậc 1: +spec
    if let Some(spec) = plus {
        return ket_qua_tu_spec(home, spec, NguonChon::PlusArg);
    }
    // Bậc 2: VIS_TOOLCHAIN
    if let Ok(v) = std::env::var("VIS_TOOLCHAIN") {
        let v = v.trim().to_string();
        if !v.is_empty() {
            return ket_qua_tu_spec(home, v, NguonChon::Env);
        }
    }
    // Bậc 3: overrides
    if let Some((spec, path)) = tim_override(cwd, &st) {
        return ket_qua_tu_spec(home, spec, NguonChon::Override(path));
    }
    // Bậc 4: vis-toolchain.toml / .vis-version parent-walk
    if let Some((spec, path, la_toml)) = tim_tep_ghim(cwd) {
        let nguon = if la_toml {
            NguonChon::ToolchainFile(path)
        } else {
            NguonChon::VersionFile(path)
        };
        return ket_qua_tu_spec(home, spec, nguon);
    }
    // Bậc 5: default
    if let Some(spec) = st.default_toolchain.clone() {
        return ket_qua_tu_spec(home, spec, NguonChon::Default);
    }
    Err("visup: không tìm thấy toolchain (chưa có default, VIS_TOOLCHAIN, override, vis-toolchain.toml/.vis-version, hoặc +<spec>)".to_string())
}

/// Phân giải chỉ spec (bỏ qua +spec trong args) — dùng cho `visup which/show`.
pub fn giai_quyet_khong_plus(home: &Path, cwd: &Path) -> Result<KetQuaChon, String> {
    giai_quyet(home, cwd, &[])
}

fn ket_qua_tu_spec(home: &Path, spec: String, nguon: NguonChon) -> Result<KetQuaChon, String> {
    let resolved = giai_kenh(home, &spec)?;
    let target = home::host_target();
    let thu_muc = home::duong_dan_toolchain(home, &resolved, target)?;
    let vis_bin = thu_muc.join("bin").join(home::vis_bin_name());
    Ok(KetQuaChon {
        spec: resolved,
        nguon,
        thu_muc,
        vis_bin,
    })
}

/// Giải kênh toolchain: nếu `<home>/channels/<spec>` tồn tại, trả về nội dung đã trim.
/// Có kiểm tra `kiem_spec` và trả về lỗi rõ ràng.
pub fn giai_kenh(home: &Path, spec: &str) -> Result<String, String> {
    home::kiem_spec(spec)?;
    let p = home.join("channels").join(spec);
    if let Ok(s) = std::fs::read_to_string(&p) {
        let t = cat_comment_ngoai_ngoac(s.trim()).trim();
        if !t.is_empty() {
            home::kiem_spec(t)?;
            return Ok(t.to_string());
        }
    }
    Ok(spec.to_string())
}

fn canon(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

fn tim_override(cwd: &Path, st: &settings::Settings) -> Option<(String, PathBuf)> {
    if st.overrides.is_empty() {
        return None;
    }
    let cwd_c = canon(cwd);
    let mut best: Option<(usize, String, PathBuf)> = None;
    for (k, v) in &st.overrides {
        let kp = canon(Path::new(k));
        if cwd_c == kp || cwd_c.starts_with(&kp) {
            let len = kp.as_os_str().len();
            let replace = match &best {
                None => true,
                Some((bl, _, _)) => len > *bl,
            };
            if replace {
                best = Some((len, v.clone(), kp));
            }
        }
    }
    best.map(|(_, v, p)| (v, p))
}

/// Tìm `vis-toolchain.toml` hoặc `.vis-version` bằng parent-walk có biên an toàn kiểu #31.
pub fn tim_tep_ghim(cwd: &Path) -> Option<(String, PathBuf, bool)> {
    let mut cur = if cwd.is_absolute() {
        cwd.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(cwd)
    };
    cur = canon(&cur);
    let home_dir = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .map(|p| canon(&p));

    #[cfg(unix)]
    let mut last_dev: Option<u64> = None;

    for _ in 0..64 {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if let Ok(m) = std::fs::metadata(&cur) {
                let dev = m.dev();
                if let Some(ld) = last_dev {
                    if dev != ld {
                        break;
                    }
                }
                last_dev = Some(dev);
            }
        }

        let toml_p = cur.join("vis-toolchain.toml");
        if toml_p.is_file() {
            if let Some(spec) = doc_channel_toml(&toml_p) {
                return Some((spec, toml_p, true));
            }
        }
        let ver_p = cur.join(".vis-version");
        if ver_p.is_file() {
            if let Some(spec) = doc_version_file(&ver_p) {
                return Some((spec, ver_p, false));
            }
        }

        // dừng sau khi kiểm tra tới HOME hoặc gốc
        let at_home = home_dir.as_ref().is_some_and(|h| &cur == h);
        let at_root = cur.parent().is_none() || cur.parent() == Some(cur.as_path());
        if at_home || at_root {
            break;
        }
        if let Some(p) = cur.parent() {
            cur = p.to_path_buf();
        } else {
            break;
        }
    }
    None
}

fn cat_comment_ngoai_ngoac(line: &str) -> &str {
    let mut in_double = false;
    let mut in_single = false;
    let mut escape = false;
    for (i, ch) in line.char_indices() {
        if escape {
            escape = false;
            continue;
        }
        match ch {
            '\\' if in_double => escape = true,
            '"' if !in_single => in_double = !in_double,
            '\'' if !in_double => in_single = !in_single,
            '#' if !in_double && !in_single => return &line[..i],
            _ => {}
        }
    }
    line
}

fn doc_channel_toml(path: &Path) -> Option<String> {
    let s = std::fs::read_to_string(path).ok()?;
    let mut in_toolchain = false;
    for raw in s.lines() {
        let line = cat_comment_ngoai_ngoac(raw).trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[toolchain]" {
            in_toolchain = true;
            continue;
        }
        if line.starts_with('[') {
            in_toolchain = false;
            continue;
        }
        if in_toolchain {
            if let Some((k, v)) = line.split_once('=') {
                if k.trim() == "channel" {
                    let v = cat_comment_ngoai_ngoac(v).trim();
                    let val = v.trim_matches('"').trim_matches('\'').trim();
                    if !val.is_empty() {
                        return Some(val.to_string());
                    }
                }
            }
        }
    }
    None
}

fn doc_version_file(path: &Path) -> Option<String> {
    let s = std::fs::read_to_string(path).ok()?;
    for raw in s.lines() {
        let line = cat_comment_ngoai_ngoac(raw).trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        return Some(line.to_string());
    }
    None
}
