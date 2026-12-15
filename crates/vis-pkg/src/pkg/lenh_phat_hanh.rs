// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-949** — lệnh `pack`/`publish`: đóng gói qua [`super::dong_goi`], khoá publish cục bộ,
//! ghi sparse index + dọn tmp mồ côi. Tách khỏi `lenh_kho.rs` để giữ R1.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use vis_core::json::decode;
use vis_core::json::json;
use vis_core::value::Value;

use super::archive;
use super::dong_goi::dong_goi;
use super::nguon;
use super::semver::Version;
use super::vis_toml::DepToml;

use super::lenh::{cwd, dung, phan_tich};

/// **ST-898** — ghi tệp mới (`create_new`) rồi `sync_all`; lỗi thì dọn tmp, trước khi rename.
fn ghi_co_sync(p: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let kq = (|| -> std::io::Result<()> {
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(p)?;
        f.write_all(bytes)?;
        f.sync_all()
    })();
    if kq.is_err() {
        let _ = std::fs::remove_file(p);
    }
    kq
}
/// **ST-898** — fsync thư mục cha (Unix) để tên tệp sau rename bền qua sự cố.
fn dong_bo_cha(p: &Path) {
    #[cfg(unix)]
    if let Some(d) = p.parent() {
        if let Ok(f) = std::fs::File::open(d) {
            let _ = f.sync_all();
        }
    }
    #[cfg(not(unix))]
    let _ = p;
}

pub(super) fn lenh_pack(args: &[String]) -> Result<(), String> {
    let tc = phan_tich(args, "pkg pack")?;
    if !tc.pos.is_empty() {
        return Err(format!("`pack` không nhận đối số — {}", dung()));
    }
    if tc.dry_run {
        return Err("`pkg pack --dry-run` chưa hỗ trợ — bỏ `--dry-run`".to_string());
    }
    let cwd = cwd()?;
    let dg = dong_goi(&cwd, &tc)?;
    let out = tc
        .out
        .clone()
        .unwrap_or_else(|| format!("{}-{}.tar.gz", dg.name, dg.version));
    let out_p = if Path::new(&out).is_absolute() {
        std::path::PathBuf::from(&out)
    } else {
        cwd.join(&out)
    };
    if let Some(d) = out_p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
    }
    std::fs::write(&out_p, &dg.bytes)
        .map_err(|e| format!("không ghi được `{}`: {e}", out_p.display()))?;
    println!("đã đóng gói {}", out_p.display());
    println!("archive_sha256 = {}", dg.archive_sha256);
    println!("tree_sha256 = {}", dg.tree_sha256);
    if let Some(s) = &dg.sig {
        println!("signature_ed25519 = {s}");
    }
    Ok(())
}

fn deps_value(deps: &BTreeMap<String, DepToml>) -> Result<Value, String> {
    let mut pairs = Vec::new();
    for (alias, d) in deps {
        if (d.path.is_some() || d.url.is_some() || d.workspace) && d.version.is_none() {
            return Err(format!(
                "{}: phụ thuộc `{alias}` không thể publish nếu thiếu `version` (path/url phải khai kèm version khi phát hành)",
                vis_diag::code(706)
            ));
        }
        let req = d.version.clone().unwrap_or_default();
        let val = if d.package.is_some() || d.registry.is_some() {
            let mut kv = vec![(Value::Str("version".into()), Value::Str(req))];
            if let Some(p) = &d.package {
                kv.push((Value::Str("package".into()), Value::Str(p.clone())));
            }
            if let Some(r) = &d.registry {
                kv.push((Value::Str("registry".into()), Value::Str(r.clone())));
            }
            Value::map(kv)
        } else {
            Value::Str(req)
        };
        pairs.push((Value::Str(alias.clone()), val));
    }
    Ok(Value::map(pairs))
}

/// **ST-896** — khoá publish cục bộ bằng thư mục `create_dir` (tuần tự hoá đọc–sửa–ghi index).
const KHOA_PUBLISH_CHO_TOI_DA: std::time::Duration = std::time::Duration::from_secs(15);
const KHOA_PUBLISH_STALE: std::time::Duration = std::time::Duration::from_secs(300);

struct KhoaPublish {
    p: std::path::PathBuf,
}

impl Drop for KhoaPublish {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.p);
    }
}

fn khoa_publish(idx_p: &Path) -> Result<KhoaPublish, String> {
    let mut os = idx_p.as_os_str().to_os_string();
    os.push(".publish-lock");
    let p = std::path::PathBuf::from(os);
    let bat_dau = std::time::Instant::now();
    loop {
        match std::fs::create_dir(&p) {
            Ok(()) => {
                let _ = std::fs::write(p.join("pid"), std::process::id().to_string());
                return Ok(KhoaPublish { p });
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let cu = std::fs::symlink_metadata(&p)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.elapsed().ok())
                    .map(|d| d > KHOA_PUBLISH_STALE)
                    .unwrap_or(false);
                if cu {
                    return Err(format!(
                        "{}: khoá publish cũ/stale tại `{}` — kiểm tra không còn tiến trình publish rồi xoá thư mục này",
                        vis_diag::code(706),
                        p.display()
                    ));
                }
                if bat_dau.elapsed() > KHOA_PUBLISH_CHO_TOI_DA {
                    return Err(format!(
                        "{}: registry đang bị khoá publish `{}` quá {}s — thử lại sau hoặc xoá thư mục khoá nếu tiến trình cũ đã chết",
                        vis_diag::code(706),
                        p.display(),
                        KHOA_PUBLISH_CHO_TOI_DA.as_secs()
                    ));
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            Err(e) => {
                return Err(format!(
                    "không tạo được khoá publish `{}`: {e}",
                    p.display()
                ))
            }
        }
    }
}

pub(super) fn lenh_publish(args: &[String]) -> Result<(), String> {
    let tc = phan_tich(args, "pkg publish")?;
    if !tc.pos.is_empty() {
        return Err(format!("`publish` không nhận đối số — {}", dung()));
    }
    if tc.dry_run {
        return Err("`pkg publish --dry-run` chưa hỗ trợ — bỏ `--dry-run`".to_string());
    }
    let Some(reg_raw) = &tc.registry else {
        return Err("`publish` cần `--registry <dir|https://...>`".to_string());
    };
    let cwd = cwd()?;
    let dg = dong_goi(&cwd, &tc)?;
    if reg_raw.starts_with("https://") || reg_raw.starts_with("http://") {
        return Err(format!(
            "{}: publish lên registry HTTPS chưa hỗ trợ trong bản này — publish cục bộ bằng `--registry <dir>` rồi đồng bộ/mirror",
            vis_diag::code(706)
        ));
    }
    let reg_s = nguon::chuan_hoa_registry(reg_raw, &cwd)?;
    let reg = Path::new(&reg_s);
    let deps_v = deps_value(&dg.deps)?;
    let archive_rel = format!("archives/{}/{}.tar.gz", dg.name, dg.version);
    let arc_p = reg.join(&archive_rel);
    if let Some(d) = arc_p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
    }
    let idx_p = reg.join(archive::duong_index(&dg.name));
    if let Some(d) = idx_p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("không tạo được `{}`: {e}", d.display()))?;
    }
    // **ST-896** — giữ khoá suốt đọc index → kiểm trùng → ghi archive/index để hai publish
    // song song không ghi đè mất version của nhau.
    let _khoa_publish = khoa_publish(&idx_p)?;
    let mut versions: Vec<(Version, Value)> = Vec::new();
    if idx_p.is_file() {
        let text = std::fs::read_to_string(&idx_p)
            .map_err(|e| format!("không đọc được index `{}`: {e}", idx_p.display()))?;
        let Value::Map(kv) = decode(&text).map_err(|e| {
            format!(
                "{}: Sparse Index `{}` hỏng ({e}) — không ghi đè mất lịch sử",
                vis_diag::code(706),
                idx_p.display()
            )
        })?
        else {
            return Err(format!(
                "{}: Sparse Index `{}` không phải object",
                vis_diag::code(706),
                idx_p.display()
            ));
        };
        if let Some(Value::List(ds)) = vis_loader::lock_meta::lay(kv.as_slice(), "versions") {
            for it in ds.iter() {
                if let Value::Map(ik) = it {
                    if let Some(vs) = vis_loader::lock_meta::lay_chuoi(ik.as_slice(), "version") {
                        if let Ok(ver) = Version::parse(&vs) {
                            versions.push((ver, it.clone()));
                        }
                    }
                }
            }
        }
    }
    let ver_new = Version::parse(&dg.version).map_err(|e| format!("version: {e}"))?;
    if versions.iter().any(|(v, _)| v == &ver_new) {
        return Err(format!(
            "{}: phiên bản `{}@{}` đã tồn tại trong registry — không ghi đè; xoá thủ công archive/index nếu cố ý phát lại",
            vis_diag::code(706),
            dg.name,
            dg.version
        ));
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_arc = arc_p.with_extension(format!("tar.gz.tmp-{}-{stamp}", std::process::id()));
    ghi_co_sync(&tmp_arc, &dg.bytes)
        .map_err(|e| format!("không ghi được `{}`: {e}", tmp_arc.display()))?;
    std::fs::rename(&tmp_arc, &arc_p).map_err(|e| {
        let _ = std::fs::remove_file(&tmp_arc);
        format!("không ghi được `{}`: {e}", arc_p.display())
    })?;
    dong_bo_cha(&arc_p);
    let mut kv = vec![
        (Value::Str("version".into()), Value::Str(dg.version.clone())),
        (Value::Str("entry".into()), Value::Str(dg.entry.clone())),
        (Value::Str("deps".into()), deps_v),
        (Value::Str("yanked".into()), Value::Bool(false)),
        (Value::Str("archive".into()), Value::Str(archive_rel)),
        (
            Value::Str("archive_sha256".into()),
            Value::Str(dg.archive_sha256.clone()),
        ),
        (
            Value::Str("tree_sha256".into()),
            Value::Str(dg.tree_sha256.clone()),
        ),
    ];
    if let Some(s) = &dg.sig {
        kv.push((
            Value::Str("signature_ed25519".into()),
            Value::Str(s.clone()),
        ));
    }
    versions.push((ver_new, Value::map(kv)));
    versions.sort_by_key(|a| a.0);
    let mut list = Vec::new();
    for (_, v) in versions {
        list.push(v);
    }
    let root = Value::map(vec![
        (
            Value::Str("format".into()),
            Value::Str("vispkg-sparse2".into()),
        ),
        (Value::Str("name".into()), Value::Str(dg.name.clone())),
        (Value::Str("versions".into()), Value::list(list)),
    ]);
    let mut out = String::new();
    json(&root, false, &mut out);
    out.push('\n');
    let tmp = idx_p.with_extension(format!("json.tmp-{}-{stamp}", std::process::id()));
    ghi_co_sync(&tmp, out.as_bytes())
        .map_err(|e| format!("không ghi được `{}`: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &idx_p).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("không cập nhật được `{}`: {e}", idx_p.display())
    })?;
    dong_bo_cha(&idx_p);
    println!("đã publish {} {} → {}", dg.name, dg.version, reg.display());
    Ok(())
}
