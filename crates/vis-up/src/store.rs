// SPDX-License-Identifier: MIT OR Apache-2.0
//! Cài đặt, gỡ, liệt kê và xác thực toolchain trong `$VIS_HOME`.

use crate::{home, settings, sha};
use std::path::{Path, PathBuf};

/// Thông tin toolchain đã cài.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledInfo {
    /// Spec (phiên bản/kênh).
    pub spec: String,
    /// Target triple.
    pub target: String,
    /// Thư mục toolchain.
    pub path: PathBuf,
    /// SHA-256 của binary `vis`.
    pub vis_sha256: String,
}

/// Thông tin tóm tắt cho `list`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolchainEntry {
    /// Tên thư mục toolchain (`<spec>-<target>`).
    pub dir_name: String,
    /// Spec.
    pub spec: String,
    /// Target.
    pub target: String,
    /// Đường dẫn thư mục.
    pub path: PathBuf,
}

/// Cài toolchain từ archive `.tar.gz`/`.zip` (ST-404b).
pub fn install_from_archive(
    home: &Path,
    spec: &str,
    archive: &Path,
    force: bool,
) -> Result<InstalledInfo, String> {
    home::kiem_spec(spec)?;
    if !archive.is_file() {
        return Err(format!(
            "visup: archive không tồn tại: `{}`",
            archive.display()
        ));
    }
    let tmp_root = home.join("tmp");
    home::dam_bao_thu_muc(&tmp_root)?;
    let unpack = tao_muc_tam_moi(&tmp_root, &format!("unpack-{}", safe_file_name(spec)))?;
    let r = crate::archive::giai_nen(archive, &unpack);
    if let Err(e) = r {
        let _ = std::fs::remove_dir_all(&unpack);
        return Err(e);
    }
    let r = install_from_dir(home, spec, &unpack, force);
    let _ = std::fs::remove_dir_all(&unpack);
    r
}

/// Cài toolchain từ thư mục ngoại tuyến (tương thích output `bin/vis-release`).
pub fn install_from_dir(
    home: &Path,
    spec: &str,
    src_dir: &Path,
    force: bool,
) -> Result<InstalledInfo, String> {
    home::kiem_spec(spec)?;
    let target = home::host_target();
    let vis_name = home::vis_bin_name();

    if !src_dir.is_dir() {
        return Err(format!(
            "visup: thư mục nguồn không tồn tại: `{}`",
            src_dir.display()
        ));
    }

    // Xác định vị trí vis binary: gốc hoặc bin/
    let (src_vis, layout_bin) = find_vis_bin(src_dir, &vis_name)?;

    // Xác thực SHA256SUMS nếu có
    let src_sums = src_dir.join("SHA256SUMS");
    let vis_sha256 = if src_sums.is_file() {
        let da_xac_thuc = sha::verify_dir_sums(src_dir)?;
        let rel = src_vis
            .strip_prefix(src_dir)
            .unwrap_or(&src_vis)
            .to_string_lossy()
            .replace('\\', "/");
        let rel_root = vis_name.clone();
        let rel_bin = format!("bin/{vis_name}");
        let co_vis = da_xac_thuc
            .iter()
            .any(|n| n == &rel || n == &rel_root || n == &rel_bin);
        if !co_vis {
            return Err(format!(
                "visup: SHA256SUMS trong `{}` không phủ binary vis `{rel}`",
                src_dir.display()
            ));
        }
        sha::sha256_file(&src_vis)?
    } else {
        sha::sha256_file(&src_vis)?
    };

    let dst_dir = home::duong_dan_toolchain(home, spec, target)?;
    if dst_dir.exists() && !force {
        return Err(format!(
            "visup: toolchain `{spec}` ({target}) đã tồn tại; dùng --force để cài lại"
        ));
    }

    let tmp_root = home.join("tmp");
    home::dam_bao_thu_muc(&tmp_root)?;
    let stage = tao_muc_tam_moi(&tmp_root, &format!("install-{}", safe_file_name(spec)))?;
    let stage_bin = stage.join("bin");
    home::dam_bao_thu_muc(&stage_bin)?;

    // Copy vis binary
    let vis_stage = stage_bin.join(&vis_name);
    std::fs::copy(&src_vis, &vis_stage)
        .map_err(|e| format!("visup: không sao chép vis vào stage: {e}"))?;
    set_executable(&vis_stage)?;
    dong_bo_tep(&vis_stage);

    // Copy LICENSE-* and SHA256SUMS
    let mut staged_files: Vec<(String, PathBuf)> = Vec::new();
    staged_files.push((vis_name.clone(), stage_bin.join(&vis_name)));
    for name in ["LICENSE-APACHE", "LICENSE-MIT"] {
        let p = src_dir.join(name);
        if p.is_file() {
            let dst = stage.join(name);
            std::fs::copy(&p, &dst).map_err(|e| format!("visup: không sao chép {name}: {e}"))?;
            dong_bo_tep(&dst);
            staged_files.push((name.to_string(), dst));
        }
    }

    // Sinh SHA256SUMS trong stage (luôn có, để verify_installed dùng)
    let sums_content = build_sums_for_stage(&stage, &vis_name)?;
    let sums_path = stage.join("SHA256SUMS");
    std::fs::write(&sums_path, sums_content)
        .map_err(|e| format!("visup: không ghi SHA256SUMS: {e}"))?;
    dong_bo_tep(&sums_path);

    // manifest.json
    let manifest = format!(
        "{{\n  \"spec\": {},\n  \"target\": {},\n  \"vis_sha256\": {},\n  \"source\": {}\n}}\n",
        json_str(spec),
        json_str(target),
        json_str(&vis_sha256),
        json_str(&src_dir.display().to_string())
    );
    let manifest_path = stage.join("manifest.json");
    std::fs::write(&manifest_path, manifest)
        .map_err(|e| format!("visup: không ghi manifest.json: {e}"))?;
    dong_bo_tep(&manifest_path);
    dong_bo_cha(&stage.join("SHA256SUMS"));

    // Đảm bảo thư mục cha toolchains tồn tại
    if let Some(parent) = dst_dir.parent() {
        home::dam_bao_thu_muc(parent)?;
    }

    // Swap nguyên tử
    atomic_dir_swap(&stage, &dst_dir)?;

    // Shim
    ensure_shim(home)?;

    // Đặt default nếu chưa có
    let sp = settings::settings_path(home);
    let mut st = settings::Settings::load(&sp)?;
    if st.default_toolchain.is_none() {
        st.default_toolchain = Some(spec.to_string());
        st.save(&sp)?;
    }

    let _ = layout_bin;
    let _ = staged_files;
    Ok(InstalledInfo {
        spec: spec.to_string(),
        target: target.to_string(),
        path: dst_dir,
        vis_sha256,
    })
}

fn find_vis_bin(src_dir: &Path, vis_name: &str) -> Result<(PathBuf, bool), String> {
    let root = src_dir.join(vis_name);
    if root.is_file() {
        return Ok((root, false));
    }
    let bin = src_dir.join("bin").join(vis_name);
    if bin.is_file() {
        return Ok((bin, true));
    }
    Err(format!(
        "visup: không tìm thấy `{vis_name}` trong `{}` hoặc `{}/bin`",
        src_dir.display(),
        src_dir.display()
    ))
}

fn set_executable(_p: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perm = std::fs::metadata(_p)
            .map_err(|e| format!("visup: không đọc metadata `{}`: {e}", _p.display()))?
            .permissions();
        perm.set_mode(0o755);
        std::fs::set_permissions(_p, perm)
            .map_err(|e| format!("visup: không chmod `{}`: {e}", _p.display()))?;
    }
    Ok(())
}

fn safe_file_name(spec: &str) -> String {
    spec.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn json_str(s: &str) -> String {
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

fn build_sums_for_stage(stage: &Path, vis_name: &str) -> Result<String, String> {
    // Liệt kê các file cần hash: bin/vis(.exe), LICENSE-*
    let mut entries: Vec<(String, String)> = Vec::new();
    let vis_p = stage.join("bin").join(vis_name);
    entries.push((format!("bin/{vis_name}"), sha::sha256_file(&vis_p)?));
    for name in ["LICENSE-APACHE", "LICENSE-MIT"] {
        let p = stage.join(name);
        if p.is_file() {
            entries.push((name.to_string(), sha::sha256_file(&p)?));
        }
    }
    let mut out = String::new();
    for (name, hash) in entries {
        // định dạng Linux: "<hash>  <name>"
        out.push_str(&hash);
        out.push_str("  ");
        out.push_str(&name);
        out.push('\n');
    }
    Ok(out)
}

/// **ST-1026** — fsync tệp/thư mục best-effort (bền nội dung/tên qua mất điện).
fn dong_bo_tep(p: &Path) {
    if let Ok(f) = std::fs::File::open(p) {
        let _ = f.sync_all();
    }
}

fn dong_bo_cha(p: &Path) {
    if let Some(d) = p.parent().filter(|x| !x.as_os_str().is_empty()) {
        if let Ok(f) = std::fs::File::open(d) {
            let _ = f.sync_all();
        }
    }
}

/// **ST-1027** — tạo thư mục tạm mới bằng `create_dir` với tên ngẫu nhiên (nano),
/// không xoá/tái dùng đường dẫn đoán được (tránh symlink/dangling DoS).
fn tao_muc_tam_moi(root: &Path, stem: &str) -> Result<PathBuf, String> {
    let nano = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for thu in 0..8u32 {
        let cand = root.join(format!("{stem}-{}-{nano}-{thu}", std::process::id()));
        match std::fs::create_dir(&cand) {
            Ok(()) => return Ok(cand),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => {
                return Err(format!(
                    "visup: không tạo được thư mục tạm `{}`: {e}",
                    cand.display()
                ))
            }
        }
    }
    Err(format!(
        "visup: không tạo được thư mục tạm cho `{stem}` sau 8 lần"
    ))
}

fn remove_dir_safe(p: &Path) -> Result<(), String> {
    std::fs::remove_dir_all(p).map_err(|e| format!("visup: không xoá được `{}`: {e}", p.display()))
}

fn atomic_dir_swap(stage: &Path, dst: &Path) -> Result<(), String> {
    // A1 (ST-403d): không xoá dst trước khi stage sẵn sàng; backup + rollback.
    let nano = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = dst
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("toolchain")
        .to_string();
    let mut backup = None;
    for thu in 0..8u32 {
        let cand = dst.with_file_name(format!("{base}.old-{}-{nano}-{thu}", std::process::id()));
        match std::fs::symlink_metadata(&cand) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                backup = Some(cand);
                break;
            }
            Ok(_) => continue,
            Err(e) => {
                return Err(format!(
                    "visup: không kiểm tra được backup `{}`: {e}",
                    cand.display()
                ))
            }
        }
    }
    let Some(backup) = backup else {
        return Err(format!(
            "visup: không tạo được tên backup cho `{}`",
            dst.display()
        ));
    };
    let had_dst = dst.exists();
    if had_dst {
        std::fs::rename(dst, &backup).map_err(|e| {
            format!(
                "visup: không di chuyển backup `{}` -> `{}`: {e}",
                dst.display(),
                backup.display()
            )
        })?;
    }

    let rename_result = std::fs::rename(stage, dst);
    match rename_result {
        Ok(()) => {
            dong_bo_cha(dst);
            if had_dst {
                let _ = std::fs::remove_dir_all(&backup);
            }
            Ok(())
        }
        Err(e) => {
            // fallback copy tree
            let copy_result = copy_dir_recursive(stage, dst);
            match copy_result {
                Ok(()) => {
                    dong_bo_cha(dst);
                    let _ = std::fs::remove_dir_all(stage);
                    if had_dst {
                        let _ = std::fs::remove_dir_all(&backup);
                    }
                    Ok(())
                }
                Err(e2) => {
                    // rollback
                    let _ = std::fs::remove_dir_all(dst);
                    if had_dst {
                        let _ = std::fs::rename(&backup, dst);
                        dong_bo_cha(dst);
                    }
                    Err(format!(
                        "visup: không đổi tên `{}` -> `{}`: {e}; copy fallback: {e2}",
                        stage.display(),
                        dst.display()
                    ))
                }
            }
        }
    }
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    let mut dem_tep = 0usize;
    let mut tong_byte = 0u64;
    copy_dir_recursive_dem(src, dst, &mut dem_tep, &mut tong_byte)
}

/// **ST-1113** — bản đệ quy có bộ đếm tệp/tổng byte dùng chung với trần giải nén archive
/// (256 tệp / 64 MiB), tránh fallback copy phình vô hạn khi rename thất bại.
fn copy_dir_recursive_dem(
    src: &Path,
    dst: &Path,
    dem_tep: &mut usize,
    tong_byte: &mut u64,
) -> Result<(), String> {
    let md_goc = std::fs::symlink_metadata(src)
        .map_err(|e| format!("visup: không đọc metadata `{}`: {e}", src.display()))?;
    if md_goc.file_type().is_symlink() || !md_goc.file_type().is_dir() {
        return Err(format!(
            "visup: nguồn sao chép `{}` không phải thư mục thật (hoặc là symlink)",
            src.display()
        ));
    }
    home::dam_bao_thu_muc(dst)?;
    for entry in
        std::fs::read_dir(src).map_err(|e| format!("visup: không đọc `{}`: {e}", src.display()))?
    {
        let entry = entry.map_err(|e| format!("visup: lỗi đọc dir: {e}"))?;
        let p = entry.path();
        let to = dst.join(entry.file_name());
        let md = std::fs::symlink_metadata(&p)
            .map_err(|e| format!("visup: không đọc `{}`: {e}", p.display()))?;
        let ft = md.file_type();
        if ft.is_symlink() {
            return Err(format!(
                "visup: không sao chép symlink `{}` trong fallback",
                p.display()
            ));
        }
        if ft.is_dir() {
            copy_dir_recursive_dem(&p, &to, dem_tep, tong_byte)?;
        } else if ft.is_file() {
            *dem_tep = dem_tep.saturating_add(1);
            if *dem_tep > crate::archive::GIOI_HAN_TEP {
                return Err(format!(
                    "visup: thư mục nguồn vượt quá {} tệp trong fallback",
                    crate::archive::GIOI_HAN_TEP
                ));
            }
            let tong = tong_byte.saturating_add(md.len());
            if tong > crate::archive::GIOI_HAN_TONG {
                return Err(format!(
                    "visup: thư mục nguồn vượt quá giới hạn {} byte trong fallback",
                    crate::archive::GIOI_HAN_TONG
                ));
            }
            *tong_byte = tong;
            std::fs::copy(&p, &to)
                .map_err(|e| format!("visup: không sao chép `{}`: {e}", p.display()))?;
            dong_bo_tep(&to);
            #[cfg(unix)]
            {
                let _ = std::fs::set_permissions(&to, md.permissions());
            }
        } else {
            return Err(format!(
                "visup: không sao chép mục đặc biệt `{}` trong fallback",
                p.display()
            ));
        }
    }
    Ok(())
}

/// Tạo shim `<home>/bin/vis(.exe)` nếu chưa có (hardlink tới current_exe, fallback copy).
pub fn ensure_shim(home: &Path) -> Result<PathBuf, String> {
    let bin_dir = home.join("bin");
    home::dam_bao_thu_muc(&bin_dir)?;
    let shim = bin_dir.join(home::vis_bin_name());
    // **ST-1026**: chỉ chấp nhận tệp thường thật; symlink/dangling/khác ⇒ sync_shim
    // (nguyên tử, thay link chứ không ghi xuyên qua đích của link).
    if let Ok(md) = std::fs::symlink_metadata(&shim) {
        if md.file_type().is_file() {
            return Ok(shim);
        }
        return sync_shim(home);
    }
    sync_shim(home)
}

/// Đồng bộ shim `<home>/bin/vis(.exe)` tới `current_exe()` (tạo mới hoặc thay thế).
/// **ST-1023**: dựng tệp tạm cạnh đích (create_new + fsync) rồi rename nguyên tử để
/// không có cửa sổ mất shim khi cập nhật; chỉ xoá đích khi rename kiểu Windows cần.
pub fn sync_shim(home: &Path) -> Result<PathBuf, String> {
    let bin_dir = home.join("bin");
    home::dam_bao_thu_muc(&bin_dir)?;
    let shim = bin_dir.join(home::vis_bin_name());
    let cur =
        std::env::current_exe().map_err(|e| format!("visup: không xác định current_exe: {e}"))?;
    let nano = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut tmp = None;
    for thu in 0..8u32 {
        let cand = bin_dir.join(format!(
            ".{}.tmp-{}-{nano}-{thu}",
            home::vis_bin_name(),
            std::process::id()
        ));
        match std::fs::hard_link(&cur, &cand) {
            Ok(()) => {
                tmp = Some(cand);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => {}
        }
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        match opts.open(&cand) {
            Ok(mut out) => {
                let kq = (|| -> std::io::Result<()> {
                    let mut inp = std::fs::File::open(&cur)?;
                    std::io::copy(&mut inp, &mut out)?;
                    out.sync_all()
                })();
                if let Err(e) = kq {
                    let _ = std::fs::remove_file(&cand);
                    return Err(format!("visup: không tạo shim `{}`: {e}", shim.display()));
                }
                tmp = Some(cand);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("visup: không tạo shim `{}`: {e}", shim.display())),
        }
    }
    let Some(tmp) = tmp else {
        return Err(format!(
            "visup: không tạo được tệp tạm cho shim `{}`",
            shim.display()
        ));
    };
    if let Err(e) = set_executable(&tmp) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    if let Ok(f) = std::fs::File::open(&tmp) {
        let _ = f.sync_all();
    }
    match std::fs::rename(&tmp, &shim) {
        Ok(()) => {}
        Err(e) => {
            if shim.exists() {
                let _ = std::fs::remove_file(&shim);
            }
            std::fs::rename(&tmp, &shim).map_err(|e2| {
                let _ = std::fs::remove_file(&tmp);
                format!(
                    "visup: không đặt shim `{}`: {e}; lần hai: {e2}",
                    shim.display()
                )
            })?;
        }
    }
    if let Ok(d) = std::fs::File::open(&bin_dir) {
        let _ = d.sync_all();
    }
    Ok(shim)
}

/// Liệt kê toolchain đã cài trong `<home>/toolchains`.
pub fn list(home: &Path) -> Result<Vec<ToolchainEntry>, String> {
    let dir = home.join("toolchains");
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    let rd = std::fs::read_dir(&dir)
        .map_err(|e| format!("visup: không đọc `{}`: {e}", dir.display()))?;
    for ent in rd {
        let ent = ent.map_err(|e| format!("visup: lỗi đọc dir: {e}"))?;
        let p = ent.path();
        if !p.is_dir() {
            continue;
        }
        let Some(name) = p.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        // name = <spec>-<target>, target có nhiều dấu '-'
        if let Some((spec, target)) = split_spec_target(name) {
            out.push(ToolchainEntry {
                dir_name: name.to_string(),
                spec,
                target,
                path: p,
            });
        }
    }
    out.sort_by(|a, b| a.dir_name.cmp(&b.dir_name));
    Ok(out)
}

fn split_spec_target(dir_name: &str) -> Option<(String, String)> {
    // Known target suffixes - match longest
    let targets = [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "aarch64-apple-darwin",
        "x86_64-apple-darwin",
        "x86_64-pc-windows-msvc",
        "aarch64-pc-windows-msvc",
        "i686-unknown-linux-gnu",
        "unknown-unknown-unknown",
    ];
    for t in targets {
        let suf = format!("-{t}");
        if dir_name.ends_with(&suf) {
            let spec = &dir_name[..dir_name.len() - suf.len()];
            if !spec.is_empty() {
                return Some((spec.to_string(), t.to_string()));
            }
        }
    }
    // fallback: split at last '-' that forms a plausible target? simpler: rsplitn
    None
}

/// Gỡ toolchain. Nếu là default và !force => lỗi.
pub fn uninstall(home: &Path, spec: &str, force: bool) -> Result<(), String> {
    home::kiem_spec(spec)?;
    let target = home::host_target();
    let dst_dir = home::duong_dan_toolchain(home, spec, target)?;
    if !dst_dir.exists() {
        return Err(format!(
            "visup: toolchain `{spec}` ({target}) chưa được cài"
        ));
    }
    let sp = settings::settings_path(home);
    let mut st = settings::Settings::load(&sp)?;
    let is_default = st.default_toolchain.as_deref() == Some(spec);
    if is_default && !force {
        return Err(format!(
            "visup: `{spec}` đang là default toolchain; dùng --force để gỡ"
        ));
    }
    remove_dir_safe(&dst_dir)?;
    if is_default {
        st.default_toolchain = None;
        st.save(&sp)?;
    }
    // xoá overrides trỏ tới spec này? không bắt buộc, nhưng sạch hơn
    st.overrides.retain(|_, v| v != spec);
    st.save(&sp)?;
    Ok(())
}

/// Xác thực SHA256SUMS của toolchain đã cài.
pub fn verify_installed(home: &Path, spec: &str) -> Result<Vec<String>, String> {
    home::kiem_spec(spec)?;
    let target = home::host_target();
    let dst_dir = home::duong_dan_toolchain(home, spec, target)?;
    if !dst_dir.exists() {
        return Err(format!(
            "visup: toolchain `{spec}` ({target}) chưa được cài"
        ));
    }
    sha::verify_dir_sums(&dst_dir)
}

/// Kết quả xác thực một toolchain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KetQuaVerify {
    /// Spec của toolchain.
    pub spec: String,
    /// Kết quả: danh sách tệp đã xác thực hoặc lỗi.
    pub ket_qua: Result<Vec<String>, String>,
}

/// Xác thực tất cả toolchain đã cài.
pub fn verify_all(home: &Path) -> Result<Vec<KetQuaVerify>, String> {
    let entries = list(home)?;
    let mut out = Vec::new();
    for e in entries {
        let ket_qua = sha::verify_dir_sums(&e.path);
        out.push(KetQuaVerify {
            spec: e.spec,
            ket_qua,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn st1113_copy_dir_recursive_chan_tran_tep_va_tong_byte() {
        let d = std::env::temp_dir().join(format!("visup-st1113-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let nhieu = d.join("nhieu");
        std::fs::create_dir_all(&nhieu).unwrap();
        for i in 0..=crate::archive::GIOI_HAN_TEP {
            std::fs::write(nhieu.join(format!("f{i}")), b"").unwrap();
        }
        let e = copy_dir_recursive(&nhieu, &d.join("dst-nhieu")).unwrap_err();
        assert!(e.contains("256 tệp"), "{e}");
        let lon = d.join("lon");
        std::fs::create_dir_all(&lon).unwrap();
        let f = std::fs::File::create(lon.join("big")).unwrap();
        f.set_len(crate::archive::GIOI_HAN_TONG + 1).unwrap();
        drop(f);
        let e2 = copy_dir_recursive(&lon, &d.join("dst-lon")).unwrap_err();
        assert!(e2.contains("byte"), "{e2}");
        let nho = d.join("nho");
        std::fs::create_dir_all(&nho).unwrap();
        std::fs::write(nho.join("a"), b"abc").unwrap();
        copy_dir_recursive(&nho, &d.join("dst-nho")).unwrap();
        assert_eq!(std::fs::read(d.join("dst-nho/a")).unwrap(), b"abc");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn st1027_tao_muc_tam_moi_khong_dung_ten_doan_duoc() {
        let d = std::env::temp_dir().join(format!("visup-st1027-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let a = tao_muc_tam_moi(&d, "install-x").unwrap();
        let b = tao_muc_tam_moi(&d, "install-x").unwrap();
        assert_ne!(a, b);
        assert!(a.is_dir() && b.is_dir());
        // Tên cũ đoán được không ảnh hưởng tạo mới.
        #[cfg(unix)]
        {
            let victim = d.join("victim");
            std::os::unix::fs::symlink(d.join("khong-co"), &victim).unwrap();
            let c = tao_muc_tam_moi(&d, "unpack-x").unwrap();
            assert!(c.is_dir());
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn st1023_sync_shim_nguyen_tu_khong_sot_tmp() {
        let d = std::env::temp_dir().join(format!("visup-st1023-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("bin")).unwrap();
        let shim = d.join("bin").join(home::vis_bin_name());
        std::fs::write(&shim, b"cu").unwrap();
        let got = sync_shim(&d).expect("sync shim");
        assert_eq!(got, shim);
        let cur = std::env::current_exe().unwrap();
        assert_eq!(std::fs::read(&shim).unwrap(), std::fs::read(&cur).unwrap());
        let sot: Vec<_> = std::fs::read_dir(d.join("bin"))
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
            .collect();
        assert!(sot.is_empty(), "không sót tmp: {sot:?}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn st1026_ensure_shim_khong_ghi_xuyen_symlink() {
        let d = std::env::temp_dir().join(format!("visup-st1026-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("bin")).unwrap();
        std::fs::create_dir_all(d.join("kit")).unwrap();
        let victim = d.join("kit").join("victim");
        std::fs::write(&victim, b"NAN").unwrap();
        let shim = d.join("bin").join(home::vis_bin_name());
        std::os::unix::fs::symlink(&victim, &shim).unwrap();
        ensure_shim(&d).unwrap();
        assert_eq!(std::fs::read(&victim).unwrap(), b"NAN");
        let md = std::fs::symlink_metadata(&shim).unwrap();
        assert!(md.file_type().is_file(), "shim phải thành tệp thường");
        // Dangling symlink không được tạo tệp tại đích link.
        let victim2 = d.join("kit").join("missing");
        let shim2 = d.join("bin2");
        std::fs::create_dir_all(&shim2).unwrap();
        let s2 = shim2.join(home::vis_bin_name());
        std::os::unix::fs::symlink(&victim2, &s2).unwrap();
        let home2 = d.join("h2");
        std::fs::create_dir_all(home2.join("bin")).unwrap();
        let s3 = home2.join("bin").join(home::vis_bin_name());
        std::os::unix::fs::symlink(&victim2, &s3).unwrap();
        ensure_shim(&home2).unwrap();
        assert!(!victim2.exists(), "không được ghi qua dangling symlink");
        let _ = std::fs::remove_dir_all(&d);
    }
}
