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
/// **ST-949** — ghi tmp đã sync, rename vào đích rồi fsync thư mục cha; lỗi ở
/// bước nào cũng dọn tmp. (Hai điểm gọi ở publish trước đây lặp cùng mẫu này.)
fn ghi_tmp_sync_rename(tmp: &Path, dest: &Path, bytes: &[u8]) -> Result<(), String> {
    ghi_co_sync(tmp, bytes).map_err(|e| format!("không ghi được `{}`: {e}", tmp.display()))?;
    std::fs::rename(tmp, dest).map_err(|e| {
        let _ = std::fs::remove_file(tmp);
        format!("không ghi được `{}`: {e}", dest.display())
    })?;
    dong_bo_cha(dest);
    Ok(())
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
    if tc.dry_run {
        println!(
            "(dry-run) sẽ đóng gói {} ({} byte, archive_sha256 = {}, tree_sha256 = {}) — không ghi tệp",
            out_p.display(),
            dg.bytes.len(),
            dg.archive_sha256,
            dg.tree_sha256
        );
        if let Some(s) = &dg.sig {
            println!("signature_ed25519 = {s}");
        }
        return Ok(());
    }
    super::ghi_tmp_create_new(&out_p, &dg.bytes)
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

/// **ST-949** — dọn `*.tmp-<pid>-*` mồ côi (crash giữa ghi và rename) trong một
/// thư mục đích của registry. Best-effort tuyệt đối: lỗi đọc thư mục/metadata
/// đều bỏ qua, không bao giờ làm hỏng phiên publish đang chạy.
fn don_tmp_publish(dir: &Path) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(md) = p.symlink_metadata() else {
            continue;
        };
        if !md.file_type().is_file() {
            continue; // chỉ tệp thường — không symlink, không thư mục
        }
        if !tmp_publish_con_song(&p) {
            let _ = std::fs::remove_file(&p);
        }
    }
}

/// Tmp thuộc tiến trình còn sống thì giữ. Không parse được pid ⇒ giữ (fail-safe:
/// sót một tệp rác còn hơn xoá nhầm tệp đang ghi).
fn tmp_publish_con_song(p: &Path) -> bool {
    let Some(ten) = p.file_name().and_then(|s| s.to_str()) else {
        return true;
    };
    // **ST-984**: lấy đoạn sau ".tmp-" CUỐI CÙNG (đúng `<pid>-<stamp>` thật) — tên gói chứa
    // ".tmp-" (vd `a.tmp-5.json.tmp-<pid>-<stamp>`) không còn làm lệch pid như `split().nth(1)` cũ.
    let Some(pid) = ten
        .rsplit_once(".tmp-")
        .and_then(|(_, sau)| sau.split('-').next())
        .and_then(|s| s.parse::<u32>().ok())
    else {
        return true;
    };
    if pid == std::process::id() {
        return true;
    }
    #[cfg(target_os = "linux")]
    {
        Path::new("/proc").join(pid.to_string()).exists()
    }
    #[cfg(not(target_os = "linux"))]
    {
        // Không có API dò pid sống trong std cho nền khác: chỉ coi là chết khi
        // mtime đã quá 24 giờ. Mới/tương lai ⇒ giữ (fail-safe giữ-thừa vô hại).
        match p.metadata().and_then(|m| m.modified()) {
            Ok(t) => t.elapsed().map(|d| d.as_secs() < 86400).unwrap_or(true),
            Err(_) => true,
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
    don_tmp_publish(arc_p.parent().unwrap_or(Path::new("")));
    if let Some(d) = idx_p.parent() {
        don_tmp_publish(d);
    }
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
    ghi_tmp_sync_rename(&tmp_arc, &arc_p, &dg.bytes)?;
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
    ghi_tmp_sync_rename(&tmp, &idx_p, out.as_bytes())?;
    println!("đã publish {} {} → {}", dg.name, dg.version, reg.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(tag: &str) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static DEM: AtomicUsize = AtomicUsize::new(0);
        let n = DEM.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("vis-st949u-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("tmp");
        d
    }

    #[test]
    fn st949_ghi_tmp_sync_rename_thanh_cong_va_don_tmp_khi_loi() {
        let d = tmp_dir("rename");
        let tmp = d.join("a.tmp-1");
        let dest = d.join("a");
        ghi_tmp_sync_rename(&tmp, &dest, b"noi-dung").unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"noi-dung");
        assert!(!tmp.exists(), "tmp phải được rename đi");
        // Đích là thư mục không rỗng ⇒ rename tệp→thư mục lỗi, tmp phải được dọn.
        let dest_dir = d.join("b");
        std::fs::create_dir_all(&dest_dir).unwrap();
        std::fs::write(dest_dir.join("giu.txt"), b"x").unwrap();
        let tmp2 = d.join("b.tmp-2");
        assert!(ghi_tmp_sync_rename(&tmp2, &dest_dir, b"moi").is_err());
        assert!(!tmp2.exists(), "rename lỗi phải dọn tmp");
        assert_eq!(std::fs::read(dest_dir.join("giu.txt")).unwrap(), b"x");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// **ST-984** — nhánh non-Linux giữ tmp mới (< 24h) và dọn tmp quá hạn; trước đây so sánh
    /// ngược `>= 86400` nên tệp cũ bị giữ vĩnh viễn còn tệp đang ghi bị xoá.
    #[cfg(not(target_os = "linux"))]
    #[test]
    fn st984_tmp_publish_non_linux_dung_chieu_thoi_gian() {
        let d = tmp_dir("nonlinux");
        let moi = d.join("moi.tmp-4294967295-1");
        let cu = d.join("cu.tmp-4294967295-2");
        std::fs::write(&moi, b"moi").unwrap();
        std::fs::write(&cu, b"cu").unwrap();
        let t = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 86400);
        let f = std::fs::OpenOptions::new().write(true).open(&cu).unwrap();
        f.set_modified(t).unwrap();
        drop(f);
        assert!(tmp_publish_con_song(&moi));
        assert!(!tmp_publish_con_song(&cu));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn st949_don_tmp_publish_chi_xoa_tmp_pid_chet() {
        let d = tmp_dir("don");
        let file = |ten: &str| d.join(ten);
        let cu = file("x.tar.gz.tmp-4294967295-1");
        std::fs::write(&cu, b"cu").unwrap();
        let t = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 86400);
        let f = std::fs::OpenOptions::new().write(true).open(&cu).unwrap();
        f.set_modified(t).unwrap();
        drop(f);
        let song = file(&format!("y.tar.gz.tmp-{}-1", std::process::id()));
        std::fs::write(&song, b"song").unwrap();
        // **ST-984**: tên gói chứa ".tmp-" — pid thật nằm ở đoạn cuối.
        let giu_la = file(&format!(
            "a.tmp-4294967295.tar.gz.tmp-{}-1",
            std::process::id()
        ));
        std::fs::write(&giu_la, b"song").unwrap();
        let xoa_la = file(&format!(
            "b.tmp-{}.tar.gz.tmp-4294967295-1",
            std::process::id()
        ));
        std::fs::write(&xoa_la, b"cu").unwrap();
        let f2 = std::fs::OpenOptions::new()
            .write(true)
            .open(&xoa_la)
            .unwrap();
        f2.set_modified(t).unwrap();
        drop(f2);
        let khong_parse = file("khong.tmp-abc");
        std::fs::write(&khong_parse, b"x").unwrap();
        let thu_muc = file("dir.tmp-4294967295-2");
        std::fs::create_dir_all(&thu_muc).unwrap();
        let thuong = file("thuong.txt");
        std::fs::write(&thuong, b"x").unwrap();
        don_tmp_publish(&d);
        assert!(!cu.exists(), "tmp pid chết phải bị dọn");
        assert!(song.exists(), "tmp pid đang sống phải được giữ");
        assert!(
            giu_la.exists(),
            "pid thật (đoạn cuối) đang sống ⇒ giữ dù tên gói chứa .tmp-"
        );
        assert!(!xoa_la.exists(), "pid thật ở đoạn cuối đã chết ⇒ dọn");
        assert!(khong_parse.exists(), "tên không parse được phải được giữ");
        assert!(thu_muc.exists(), "thư mục không được xoá");
        assert!(thuong.exists(), "tệp thường khác không được xoá");
        let _ = std::fs::remove_dir_all(&d);
    }
}
