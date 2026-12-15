// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880b (ADR-026 §2.5)** — hiển thị (`list`/`tree`/`verify`/`outdated`) và xuất bản
//! (`vendor`/`keygen`) trên `vis.toml` + `vis.lock` v4 + Global Store. Lõi đóng gói ở
//! `dong_goi.rs`, `pack`/`publish` ở `lenh_phat_hanh.rs` (ST-949).

use std::io::Write;
use std::path::{Path, PathBuf};

use vis_core::host::NetHost;
use vis_loader::home;
use vis_loader::lock_meta::{doc_lock, GoiKhoa, Khoa};

use super::archive;
use super::nguon;
use super::resolver::{KhoNguon, NguonChiDinh};
use super::semver::Version;
use super::store;
use super::{gop_trust_keys, store::GoiNoiDung};
use crate::pkg_sig;

use super::lenh::{cwd, dung, goc_du_an, kiem_goi_trong_kho, phan_tich};

pub(super) fn chay(lenh: &str, args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    match lenh {
        "list" => lenh_list(args),
        "tree" => lenh_tree(args),
        "verify" => lenh_verify(args),
        "outdated" => lenh_outdated(args, net),
        "pack" => super::lenh_phat_hanh::lenh_pack(args),
        "publish" => super::lenh_phat_hanh::lenh_publish(args),
        "vendor" => lenh_vendor(args),
        "keygen" => lenh_keygen(args),
        khac => Err(format!("lệnh lạ `{khac}` — {}", dung())),
    }
}

fn lenh_list(args: &[String]) -> Result<(), String> {
    let tc = phan_tich(args, "pkg list")?;
    if !tc.pos.is_empty() {
        return Err(format!("`list` không nhận đối số — {}", dung()));
    }
    let cwd = goc_du_an()?;
    let khoa = doc_lock(&cwd.join("vis.lock"), true)?;
    if tc.json {
        let mut out = String::from("{\"packages\":[");
        for (i, g) in khoa.goi.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&format!(
                "{{\"name\":\"{}\",\"version\":\"{}\",\"source\":\"{}\",\"entry\":\"{}\",\"tree_sha256\":\"{}\",\"archive_sha256\":\"{}\"}}",
                crate::json_esc::esc(&g.name),
                crate::json_esc::esc(&g.version),
                crate::json_esc::esc(&g.source),
                crate::json_esc::esc(&g.entry),
                crate::json_esc::esc(g.tree_sha256.as_deref().unwrap_or("")),
                crate::json_esc::esc(g.archive_sha256.as_deref().unwrap_or(""))
            ));
        }
        out.push_str("]}");
        println!("{out}");
        return Ok(());
    }
    for g in &khoa.goi {
        let bam = g
            .tree_sha256
            .as_deref()
            .or(g.archive_sha256.as_deref())
            .unwrap_or("-");
        println!("{} {} {}", g.name, g.version, &bam[..12.min(bam.len())]);
    }
    Ok(())
}

fn lenh_tree(args: &[String]) -> Result<(), String> {
    let tc = phan_tich(args, "pkg tree")?;
    if !tc.pos.is_empty() {
        return Err(format!("`tree` không nhận đối số — {}", dung()));
    }
    let cwd = goc_du_an()?;
    let khoa = doc_lock(&cwd.join("vis.lock"), true)?;
    let tim = |cap: &str| khoa.tim_theo_cap(cap);
    if tc.json {
        let mut pk = Vec::new();
        for g in &khoa.goi {
            let mut deps: Vec<String> = g
                .deps
                .iter()
                .map(|(k, v)| {
                    format!(
                        "[\"{}\",\"{}\"]",
                        crate::json_esc::esc(k),
                        crate::json_esc::esc(v)
                    )
                })
                .collect();
            deps.sort();
            pk.push(format!(
                "{{\"name\":\"{}\",\"version\":\"{}\",\"deps\":[{}]}}",
                crate::json_esc::esc(&g.name),
                crate::json_esc::esc(&g.version),
                deps.join(",")
            ));
        }
        let mut root_hat: Vec<String> = khoa
            .root_deps
            .iter()
            .chain(khoa.root_dev_deps.iter())
            .map(|(a, c)| {
                format!(
                    "[\"{}\",\"{}\"]",
                    crate::json_esc::esc(a),
                    crate::json_esc::esc(c)
                )
            })
            .collect();
        root_hat.sort();
        println!(
            "{{\"roots\":[{}],\"packages\":[{}]}}",
            root_hat.join(","),
            pk.join(",")
        );
        return Ok(());
    }
    fn in_cay(
        khoa: &Khoa,
        cap: &str,
        prefix: &str,
        da_tham: &mut std::collections::BTreeSet<String>,
        aliases: Option<&str>,
    ) {
        if !da_tham.insert(cap.to_string()) {
            println!("{prefix}* {cap}");
            return;
        }
        if let Some(alias) = aliases {
            print!("{prefix}{alias} -> ");
        }
        let Some(g) = khoa.tim_theo_cap(cap) else {
            println!("{prefix}{cap} (thiếu trong lock)");
            return;
        };
        println!("{} {}", g.name, g.version);
        let n = g.deps.len();
        for (i, (alias, c)) in g.deps.iter().enumerate() {
            let last = i + 1 == n;
            let con = if last { "└── " } else { "├── " };
            let p2 = format!("{prefix}{}", if last { "    " } else { "│   " });
            let mut dd = da_tham.clone();
            in_cay(khoa, c, &format!("{prefix}{con}"), &mut dd, Some(alias));
            let _ = p2;
        }
        da_tham.remove(cap);
    }
    for (alias, cap) in khoa.root_deps.iter() {
        let mut da = std::collections::BTreeSet::new();
        in_cay(&khoa, cap, "", &mut da, Some(alias));
    }
    for (alias, cap) in khoa.root_dev_deps.iter() {
        println!("[dev]");
        let mut da = std::collections::BTreeSet::new();
        in_cay(&khoa, cap, "", &mut da, Some(alias));
    }
    for (ten, tv) in &khoa.workspace_members {
        for (alias, cap) in &tv.deps {
            println!("[{ten}]");
            let mut da = std::collections::BTreeSet::new();
            in_cay(&khoa, cap, "", &mut da, Some(alias));
        }
        for (alias, cap) in &tv.dev_deps {
            println!("[{ten} dev]");
            let mut da = std::collections::BTreeSet::new();
            in_cay(&khoa, cap, "", &mut da, Some(alias));
        }
    }
    let _ = tim;
    Ok(())
}

fn lenh_verify(args: &[String]) -> Result<(), String> {
    let tc = phan_tich(args, "pkg verify")?;
    if !tc.pos.is_empty() {
        return Err(format!("`verify` không nhận đối số — {}", dung()));
    }
    let cwd = goc_du_an()?;
    let da = nguon::doc_du_an(&cwd)?;
    let khoa = doc_lock(&cwd.join("vis.lock"), true)?;
    let Some(mh) = &khoa.manifest_hash else {
        return Err(format!(
            "{}: `vis.lock` thiếu `manifest_hash` — chạy `vis sync`",
            vis_diag::code(706)
        ));
    };
    let hien = nguon::bam_manifest_du_an(&da);
    if mh != &hien {
        return Err(format!(
            "{}: `vis.toml` đã thay đổi so với `vis.lock` (manifest_hash lệch) — chạy `vis sync`",
            vis_diag::code(706)
        ));
    }
    let mut so_tep = 0usize;
    for g in &khoa.goi {
        so_tep += kiem_goi_trong_kho(&cwd, g, true)?;
    }
    // Kiểm chữ ký Ed25519 theo đúng chính sách nguồn (`HTTPS`/`--require-sig`/khoá tin cậy).
    let keys = gop_trust_keys(&da.root, &tc.keys)?;
    for g in &khoa.goi {
        if g.source.starts_with("path+") {
            continue;
        }
        if let Some(base) = g.source.strip_prefix("registry+") {
            let base_n = nguon::chuan_hoa_registry(base, &cwd)?;
            let https = base_n.starts_with("https://");
            let duoc_mien = tc.allow_unsigned && (!https || super::sparse::la_loopback(&base_n));
            super::kiem_chu_ky_goi(
                &g.name,
                &g.version,
                (g.archive_sha256.as_deref(), g.tree_sha256.as_deref()),
                g.sig.as_deref(),
                &keys,
                https || tc.require_sig,
                duoc_mien,
            )?;
        } else if let Some(url) = g.source.strip_prefix("url+") {
            super::kiem_chu_ky_url(
                &g.name,
                &g.version,
                (g.archive_sha256.as_deref(), g.tree_sha256.as_deref()),
                g.sig.as_deref(),
                &keys,
                tc.require_sig,
                tc.allow_unsigned,
                url,
            )?;
        }
    }
    println!(
        "vis pkg verify: OK ({} gói, {} tệp)",
        khoa.goi.len(),
        so_tep
    );
    Ok(())
}

fn lay_noi_dung_cho_vendor(cwd: &Path, g: &GoiKhoa) -> Result<GoiNoiDung, String> {
    if let Some(p) = g.source.strip_prefix("path+") {
        let dir = {
            let d = Path::new(p);
            if d.is_absolute() {
                d.to_path_buf()
            } else {
                cwd.join(d)
            }
        };
        return GoiNoiDung::tu_thu_muc(&dir, Some(&g.entry));
    }
    let tree = g.tree_sha256.as_deref().ok_or_else(|| {
        format!(
            "`{}@{}` thiếu tree_sha256 trong vis.lock",
            g.name, g.version
        )
    })?;
    let vendor = cwd.join("vendor").join(format!("{}@{}", g.name, g.version));
    let dir = if vendor.is_dir() {
        vendor
    } else {
        home::duong_kho(&g.name, &g.version, tree)
    };
    if dir.is_dir() {
        store::kiem_thu_muc(&dir, tree, &g.name, &g.version)?;
        let ds = store::liet_ke_tat(&dir)?;
        let mut g2 = GoiNoiDung::tu_thu_muc_da_cai(&dir, &g.name, &g.version, &g.entry)?;
        g2.files.retain(|f| ds.contains(&f.path));
        return Ok(g2);
    }
    let cache_arc = g.archive_sha256.as_deref().map(|a| {
        home::vis_home()
            .join("cache")
            .join("downloads")
            .join(format!("{a}.tar.gz"))
    });
    if let Some(p) = cache_arc {
        // **ST-1014**: không nạp cache archive quá trần vào bộ nhớ; cache lệch hash/quá
        // lớn bị xoá để lần sync sau tải lại (khuôn `sparse::doc_cache`).
        let cache_ok = match std::fs::metadata(&p) {
            Ok(m) if m.len() as usize <= archive::MAX_TAR => true,
            Ok(_) => {
                let _ = std::fs::remove_file(&p);
                false
            }
            Err(_) => false,
        };
        if cache_ok {
            if let Ok(bytes) = std::fs::read(&p) {
                if let Some(a) = &g.archive_sha256 {
                    let thuc = archive::sha256_hex(&bytes);
                    if &thuc != a {
                        let _ = std::fs::remove_file(&p);
                        return Err(format!(
                            "{}: `{}@{}` archive_sha256 lệch vis.lock khi vendor",
                            vis_diag::code(707),
                            g.name,
                            g.version
                        ));
                    }
                }
                let map = archive::boc_thu_muc_goc(archive::giai_tar_gz(&bytes)?);
                let g2 = GoiNoiDung::tu_tar(&map, &g.name, &g.version, Some(&g.entry))?;
                if g2.tree_sha256 != *tree {
                    return Err(format!(
                        "{}: `{}@{}` tree_sha256 lệch khi vendor",
                        vis_diag::code(707),
                        g.name,
                        g.version
                    ));
                }
                return Ok(g2);
            }
        }
    }
    Err(format!(
        "thiếu gói `{}@{}` trong Global Store hay `vendor/` — chạy `vis sync` trước",
        g.name, g.version
    ))
}

/// **ST-984** — một lần thử tạo gốc staging với stamp cho trước bằng `create_dir` (không
/// `create_dir_all`): tên đã bị trồng sẵn (thư mục thật hay symlink) trả `AlreadyExists`
/// nguyên văn, tuyệt đối không đi theo link hay ghi vào đích ngoài.
fn tao_staging_voi_stamp(
    out_dir: &Path,
    pid: u32,
    stamp: u128,
) -> std::io::Result<(PathBuf, PathBuf)> {
    let tmp = out_dir.join(format!(".vendor-tmp-{pid}-{stamp}"));
    std::fs::create_dir(&tmp)?;
    Ok((tmp, out_dir.join(format!(".vendor-bak-{pid}-{stamp}"))))
}

/// **ST-984** — tạo gốc staging độc quyền kèm thử tối đa 8 tên mới khi va chạm (khuôn
/// `tao_thu_muc_tam_rieng` của `vis-core::host::temp`): chỉ khi tự tạo được staging thì caller
/// mới vào đường dọn `xoa_cay`, nên tên lạ trồng sẵn không bao giờ bị xoá/ghi nhầm.
fn tao_staging(out_dir: &Path) -> Result<(PathBuf, PathBuf), String> {
    let pid = std::process::id();
    for _ in 0..8 {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        match tao_staging_voi_stamp(out_dir, pid, stamp) {
            Ok(v) => return Ok(v),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => {
                return Err(format!(
                    "không tạo được thư mục staging trong `{}`: {e}",
                    out_dir.display()
                ))
            }
        }
    }
    Err(format!(
        "không tạo được thư mục staging duy nhất trong `{}` sau 8 lần thử",
        out_dir.display()
    ))
}

fn lenh_vendor(args: &[String]) -> Result<(), String> {
    let tc = phan_tich(args, "pkg vendor")?;
    if !tc.pos.is_empty() {
        return Err(format!("`vendor` không nhận đối số — {}", dung()));
    }
    if tc.dry_run {
        return Err("`pkg vendor --dry-run` chưa hỗ trợ — bỏ `--dry-run`".to_string());
    }
    let cwd = goc_du_an()?;
    let khoa = doc_lock(&cwd.join("vis.lock"), true)?;
    let out_dir = {
        let o = tc.out.clone().unwrap_or_else(|| "vendor".to_string());
        if Path::new(&o).is_absolute() {
            std::path::PathBuf::from(o)
        } else {
            cwd.join(o)
        }
    };
    std::fs::create_dir_all(&out_dir)
        .map_err(|e| format!("không tạo được `{}`: {e}", out_dir.display()))?;
    let mut n = 0usize;
    for g in &khoa.goi {
        let nd = lay_noi_dung_cho_vendor(&cwd, g)?;
        let dest = out_dir.join(format!("{}@{}", g.name, g.version));
        // **ST-949** — ghi staging kề đích rồi hoán đổi bằng rename cùng thư mục
        // (nguyên tử theo từng gói); lỗi giữa chừng không đụng vào bản vendor cũ.
        // **ST-1015**: fsync từng tệp + fsync thư mục cha sau rename (như ST-1002/1003).
        let (tmp, bak) = tao_staging(&out_dir)?;
        let ket = (|| -> Result<(), String> {
            for f in &nd.files {
                let p = tmp.join(&f.path);
                if let Some(d) = p.parent() {
                    std::fs::create_dir_all(d)
                        .map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
                }
                store::ghi_file_sync(&p, f.noi_dung.as_bytes())?;
            }
            let tree = g.tree_sha256.as_deref().unwrap_or(&nd.tree_sha256);
            store::ghi_file_sync(
                &tmp.join(".vis-tree.sha256"),
                format!("{tree}\n").as_bytes(),
            )?;
            if dest.symlink_metadata().is_ok() {
                // Có đích cũ (kể cả symlink hỏng): đổi chỗ trước vì rename thư mục
                // đè lên thư mục tồn tại bị từ chối trên cả Linux lẫn Windows.
                std::fs::rename(&dest, &bak)
                    .map_err(|e| format!("không đổi được `{}`: {e}", dest.display()))?;
                if let Err(e) = std::fs::rename(&tmp, &dest) {
                    let _ = std::fs::rename(&bak, &dest); // hoàn nguyên best-effort
                    return Err(format!(
                        "không thay được vendor `{}` — bản cũ nằm ở `{}` nếu hoàn nguyên thất bại: {e}",
                        dest.display(),
                        bak.display()
                    ));
                }
                super::dong_bo_cha(&dest);
                let _ = store::xoa_cay(&bak);
            } else {
                std::fs::rename(&tmp, &dest)
                    .map_err(|e| format!("không chuyển staging vào `{}`: {e}", dest.display()))?;
                super::dong_bo_cha(&dest);
            }
            Ok(())
        })();
        if ket.is_err() {
            let _ = store::xoa_cay(&tmp);
        }
        ket?;
        n += 1;
    }
    println!("đã vendor {n} gói vào {}", out_dir.display());
    Ok(())
}

fn lenh_outdated(args: &[String], net: &mut dyn NetHost) -> Result<(), String> {
    let tc = phan_tich(args, "pkg outdated")?;
    if !tc.pos.is_empty() {
        return Err(format!("`outdated` không nhận đối số — {}", dung()));
    }
    let cwd = goc_du_an()?;
    let da = nguon::doc_du_an(&cwd)?;
    let khoa = doc_lock(&cwd.join("vis.lock"), true)?;
    let keys = gop_trust_keys(&da.root, &tc.keys)?;
    let mut diffs: Vec<(String, String, String)> = Vec::new();
    let mut up_to_date: Vec<(String, String)> = Vec::new();
    let mut skipped: Vec<(String, String, String)> = Vec::new();
    for g in &khoa.goi {
        let Some(base_raw) = g.source.strip_prefix("registry+") else {
            skipped.push((g.name.clone(), g.version.clone(), g.source.clone()));
            continue;
        };
        let base = nguon::chuan_hoa_registry(base_raw, &cwd)?;
        let mut cat = nguon::Catalog::moi(cwd.clone(), base.clone(), net);
        cat.trust_keys = keys.clone();
        cat.require_sig = tc.require_sig;
        cat.allow_unsigned_local = tc.allow_unsigned;
        cat.offline = tc.offline;
        let ds = cat.liet_ke(&g.name, &NguonChiDinh::Registry(base.clone()))?;
        let cur = Version::parse(&g.version).map_err(|e| format!("version hỏng: {e}"))?;
        let comp = super::resolver::compat_major(&cur);
        let newest = ds
            .iter()
            .filter(|m| !m.yanked && super::resolver::compat_major(&m.version) == comp)
            .map(|m| m.version)
            .max();
        match newest {
            Some(v) if v > cur => diffs.push((g.name.clone(), g.version.clone(), v.to_string())),
            _ => up_to_date.push((g.name.clone(), g.version.clone())),
        }
    }
    if tc.json {
        let mut s = String::from("{\"outdated\":[");
        for (i, (n, c, m)) in diffs.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"name\":\"{}\",\"current\":\"{}\",\"latest\":\"{}\"}}",
                crate::json_esc::esc(n),
                crate::json_esc::esc(c),
                crate::json_esc::esc(m)
            ));
        }
        s.push_str("],\"up_to_date\":[");
        for (i, (n, c)) in up_to_date.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"name\":\"{}\",\"current\":\"{}\"}}",
                crate::json_esc::esc(n),
                crate::json_esc::esc(c)
            ));
        }
        s.push_str("],\"skipped\":[");
        for (i, (n, c, src)) in skipped.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"name\":\"{}\",\"current\":\"{}\",\"source\":\"{}\"}}",
                crate::json_esc::esc(n),
                crate::json_esc::esc(c),
                crate::json_esc::esc(src)
            ));
        }
        s.push_str("]}");
        println!("{s}");
        return Ok(());
    }
    for (n, c, m) in &diffs {
        println!("{n} {c} -> {m}");
    }
    for (n, c) in &up_to_date {
        println!("{n} {c} (mới nhất)");
    }
    for (n, c, src) in &skipped {
        println!("{n} {c} (bỏ qua: nguồn {src})");
    }
    Ok(())
}

fn lenh_keygen(args: &[String]) -> Result<(), String> {
    let tc = phan_tich(args, "pkg keygen")?;
    if !tc.pos.is_empty() {
        return Err(format!("`keygen` không nhận đối số — {}", dung()));
    }
    if tc.dry_run {
        return Err("`pkg keygen --dry-run` chưa hỗ trợ — bỏ `--dry-run`".to_string());
    }
    let dir_raw = tc.out.clone().unwrap_or_else(|| ".".to_string());
    let dir = if Path::new(&dir_raw).is_absolute() {
        std::path::PathBuf::from(&dir_raw)
    } else {
        cwd()?.join(&dir_raw)
    };
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("không tạo được `{}`: {e}", dir.display()))?;
    let (secret, pub_k) =
        pkg_sig::sinh_khoa_ed25519().map_err(|e| format!("{}: {e}", vis_diag::code(708)))?;
    let pub_hex = pkg_sig::hex_ma(&pub_k);
    let sec_p = dir.join("ed25519.key");
    let pub_p = dir.join("ed25519.pub");
    if sec_p.exists() || pub_p.exists() {
        return Err(format!(
            "{}: khoá đã tồn tại trong `{}` — không ghi đè",
            vis_diag::code(708),
            dir.display()
        ));
    }
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts
        .open(&sec_p)
        .map_err(|e| format!("không ghi được `{}`: {e}", sec_p.display()))?;
    f.write_all(&secret)
        .map_err(|e| format!("không ghi được `{}`: {e}", sec_p.display()))?;
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&pub_p)
        .and_then(|mut f| f.write_all(format!("{pub_hex}\n").as_bytes()))
        .map_err(|e| format!("không ghi được `{}`: {e}", pub_p.display()))?;
    println!("đã sinh khoá Ed25519 trong {}", dir.display());
    println!("public key: {pub_hex}");
    println!("secret: {}", sec_p.display());
    Ok(())
}

#[cfg(test)]
mod tests_st984 {
    use super::*;

    /// **ST-984**: gốc staging không đi theo symlink/thư mục trồng sẵn tại đúng tên.
    #[test]
    fn staging_voi_stamp_khong_di_theo_symlink_va_duong_co_san() {
        let d = std::env::temp_dir().join(format!("vis-st984-stage-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let pid = std::process::id();
        let nan = d.join("nan_nhan");
        std::fs::create_dir_all(&nan).unwrap();
        std::fs::write(nan.join("sentinel.txt"), b"nguyen").unwrap();
        let ten = d.join(format!(".vendor-tmp-{pid}-42"));
        #[cfg(unix)]
        std::os::unix::fs::symlink(&nan, &ten).unwrap();
        #[cfg(not(unix))]
        std::fs::create_dir(&ten).unwrap();
        let e = tao_staging_voi_stamp(&d, pid, 42).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(nan.join("sentinel.txt")).unwrap(), b"nguyen");
        let (tmp, bak) = tao_staging_voi_stamp(&d, pid, 43).unwrap();
        let md = tmp.symlink_metadata().unwrap();
        assert!(md.is_dir() && !md.file_type().is_symlink());
        assert_eq!(bak, d.join(format!(".vendor-bak-{pid}-43")));
        let _ = std::fs::remove_dir_all(&d);
    }
}
