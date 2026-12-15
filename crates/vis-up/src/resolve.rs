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
    /// `vis.toml` của dự án (mục `[toolchain] vis = "..."`).
    VisToml(PathBuf),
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
    // Bậc 4: `vis.toml [toolchain].vis` parent-walk có biên an toàn.
    if let Some((spec, path)) = tim_vis_toml(cwd) {
        return ket_qua_tu_spec(home, spec, NguonChon::VisToml(path));
    }
    // Bậc 5: default
    if let Some(spec) = st.default_toolchain.clone() {
        return ket_qua_tu_spec(home, spec, NguonChon::Default);
    }
    Err("visup: không tìm thấy toolchain (chưa có default, VIS_TOOLCHAIN, override, vis.toml [toolchain].vis, hoặc +<spec>)".to_string())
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
/// **ST-1019** — đọc tệp nhỏ có trần (không symlink, tệp thường). Lỗi ⇒ `None`.
fn doc_nho_gioi_han(p: &Path, max: u64) -> Option<String> {
    use std::io::Read;
    let md = std::fs::symlink_metadata(p).ok()?;
    if !md.file_type().is_file() || md.len() > max {
        return None;
    }
    // **ST-1124**: mở O_NONBLOCK + kiểm lại handle trước khi đọc.
    let f = crate::archive::mo_tep_thuong(p).ok()?;
    let md2 = f.metadata().ok()?;
    if !md2.file_type().is_file() || md2.len() > max {
        return None;
    }
    let mut out = String::new();
    let mut take = f.take(max + 1);
    take.read_to_string(&mut out).ok()?;
    if out.len() as u64 > max {
        return None;
    }
    Some(out)
}

pub fn giai_kenh(home: &Path, spec: &str) -> Result<String, String> {
    home::kiem_spec(spec)?;
    let p = home.join("channels").join(spec);
    if let Some(s) = doc_nho_gioi_han(&p, 4096) {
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

/// Tìm `vis.toml` có `[toolchain].vis` bằng parent-walk tối đa 8 bậc; dừng tại `.git`,
/// `$HOME`, gốc hoặc symlink (không leo qua biên).
pub fn tim_vis_toml(cwd: &Path) -> Option<(String, PathBuf)> {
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

    for _ in 0..8 {
        if let Ok(m) = std::fs::symlink_metadata(&cur) {
            if m.file_type().is_symlink() {
                break;
            }
        }
        let toml_p = cur.join("vis.toml");
        if toml_p.is_file() {
            if let Some(spec) = doc_vis_toml_toolchain(&toml_p) {
                return Some((spec, toml_p));
            }
        }
        let at_home = home_dir.as_ref().is_some_and(|h| &cur == h);
        let at_root = cur.parent().is_none() || cur.parent() == Some(cur.as_path());
        if at_home || at_root {
            break;
        }
        if cur.join(".git").exists() {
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

fn doc_vis_toml_toolchain(path: &Path) -> Option<String> {
    let s = doc_nho_gioi_han(path, 64 * 1024)?;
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
                if k.trim() == "vis" {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn st1019_giai_kenh_chan_qua_tran_va_symlink() {
        let d = std::env::temp_dir().join(format!("visup-st1019-kenh-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let ch = d.join("channels");
        std::fs::create_dir_all(&ch).unwrap();
        std::fs::write(ch.join("beta"), "1.2.3\n").unwrap();
        assert_eq!(giai_kenh(&d, "beta").unwrap(), "1.2.3");
        // Tệp quá trần / không phải tệp thường ⇒ quay về spec gốc.
        std::fs::write(ch.join("lon"), "9".repeat(5000)).unwrap();
        assert_eq!(giai_kenh(&d, "lon").unwrap(), "lon");
        #[cfg(unix)]
        {
            std::fs::write(d.join("that"), "1.2.3").unwrap();
            std::os::unix::fs::symlink(d.join("that"), ch.join("link")).unwrap();
            assert_eq!(giai_kenh(&d, "link").unwrap(), "link");
            let fifo = ch.join("fifo");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            assert_eq!(giai_kenh(&d, "fifo").unwrap(), "fifo");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
