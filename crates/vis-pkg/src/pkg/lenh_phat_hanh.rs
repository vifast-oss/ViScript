// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-949** — lệnh `pack`/`publish`: đóng gói qua [`super::dong_goi`], khoá publish cục bộ,
//! ghi sparse index + dọn tmp mồ côi. Tách khỏi `lenh_kho.rs` để giữ R1.

use std::collections::BTreeMap;
use std::path::Path;

use vis_core::json::decode;
use vis_core::json::json;
use vis_core::value::Value;

use super::archive;
use super::dong_goi::dong_goi;
use super::nguon;
use super::semver::Version;
use super::sparse::{doc_chuoi_gioi_han, MAX_INDEX};
use super::vis_toml::DepToml;

use super::lenh::{cwd, dung, phan_tich};

/// **ST-1002** — publish ghi nguyên tử qua helper dùng chung `super::ghi_tmp_create_new`
/// (ST-994, đã bổ sung fsync thư mục cha): tmp `create_new` thử tối đa 8 tên
/// `.tmp-<pid>-<stamp>-<i>`, `sync_all` tệp, rename, fsync thư mục cha; tên trồng sẵn
/// không còn làm publish chết mà thử tên khác. Tên tmp vẫn chứa `.tmp-<pid>-…` ở đoạn
/// cuối nên `don_tmp_publish` quét mồ côi như cũ.
fn ghi_publish(dest: &Path, bytes: &[u8]) -> Result<(), String> {
    super::ghi_tmp_create_new(dest, bytes)
        .map_err(|e| format!("không ghi được `{}`: {e}", dest.display()))
}

/// **ST-1066** — đọc Sparse Index cũ nếu tồn tại: vắng ⇒ `Ok(None)`, tồn tại nhưng
/// không phải tệp thường (FIFO/thư mục/symlink) ⇒ lỗi tường minh thay vì bỏ qua âm thầm;
/// giữ tiền tố `không đọc được index` của thông điệp cũ.
fn doc_index_cu(idx_p: &Path) -> Result<Option<String>, String> {
    match std::fs::symlink_metadata(idx_p) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("không đọc được index `{}`: {e}", idx_p.display())),
        Ok(md) if !md.file_type().is_file() => {
            Err(format!("`{}` không phải tệp thường", idx_p.display()))
        }
        Ok(_) => doc_chuoi_gioi_han(idx_p, MAX_INDEX)
            .map(Some)
            .map_err(|e| format!("không đọc được index `{}`: {e}", idx_p.display())),
    }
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
        // **ST-1016**: dùng chung `store::xoa_cay` (không đi theo symlink) cho nhất quán.
        let _ = super::store::xoa_cay(&self.p);
    }
}

/// **ST-1016** — khoá phụ tuần tự hoá việc thu hồi khoá publish chết (tránh hai kẻ thu hồi
/// cùng rename-steal và cướp khoá mới). Tạo bằng `create_new`, xoá khi drop; khoá phụ
/// quá 300s (tiến trình giữ đã chết) được dọn để không kẹt vĩnh viễn.
struct KhoaThuHoi {
    p: std::path::PathBuf,
}

impl Drop for KhoaThuHoi {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.p);
    }
}

fn giu_khoa_thu_hoi(p: &Path) -> Option<KhoaThuHoi> {
    let mut os = p.as_os_str().to_os_string();
    os.push(".reclaim");
    let rp = std::path::PathBuf::from(os);
    for lan in 0..2 {
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&rp)
        {
            Ok(mut f) => {
                use std::io::Write;
                let _ = writeln!(f, "{}", std::process::id());
                return Some(KhoaThuHoi { p: rp });
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && lan == 0 => {
                let cu = std::fs::symlink_metadata(&rp)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.elapsed().ok())
                    .map(|d| d > std::time::Duration::from_secs(300))
                    .unwrap_or(false);
                if cu {
                    let _ = std::fs::remove_file(&rp);
                    continue;
                }
                return None;
            }
            Err(_) => return None,
        }
    }
    None
}

/// Kiểm + thu hồi khi đã giữ `KhoaThuHoi` (hoặc trong test truyền tuổi giả lập).
/// Chỉ rename-steal sau khi xác nhận lại pid chết dưới khoá phụ ⇒ không thể cướp khoá mới.
fn thu_hoi_khoa_publish_duoi_khoa(p: &Path, tuoi: std::time::Duration) -> bool {
    if tuoi.as_secs() < 2 {
        return false;
    }
    #[cfg(not(target_os = "linux"))]
    if tuoi.as_secs() < 86400 {
        return false;
    }
    let Ok(md) = std::fs::symlink_metadata(p) else {
        return false;
    };
    if !md.file_type().is_dir() {
        return false;
    }
    // **ST-1079**: `pid` chỉ đọc tệp thường ≤64 byte (FIFO/thiết bị không treo, tệp phình không nạp).
    let pid_p = p.join("pid");
    // **ST-1173**: helper fsio chung (O_NONBLOCK + kiểm handle + trần 64 B), giữ chính sách theo symlink.
    let Ok(bytes) = vis_core::host::fsio::doc_tep_thuong_co_tran(&pid_p, 64, false) else {
        return false;
    };
    let Ok(txt) = String::from_utf8(bytes) else {
        return false;
    };
    let Ok(pid) = txt.trim().parse::<u32>() else {
        return false;
    };
    if pid == std::process::id() {
        return false;
    }
    #[cfg(target_os = "linux")]
    if Path::new("/proc").join(pid.to_string()).exists() {
        return false;
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut os = p.as_os_str().to_os_string();
    os.push(format!(".reclaim-trash-{}-{stamp}", std::process::id()));
    let trash = std::path::PathBuf::from(os);
    if std::fs::rename(p, &trash).is_err() {
        return false;
    }
    let _ = super::store::xoa_cay(&trash);
    true
}

fn thu_hoi_khoa_publish(p: &Path) -> bool {
    let Some(_claim) = giu_khoa_thu_hoi(p) else {
        return false;
    };
    let Ok(md) = std::fs::symlink_metadata(p) else {
        return false;
    };
    if !md.file_type().is_dir() {
        return false;
    }
    let Ok(mt) = md.modified() else {
        return false;
    };
    let Ok(tuoi) = mt.elapsed() else {
        return false; // mtime tương lai ⇒ không chắc, giữ
    };
    thu_hoi_khoa_publish_duoi_khoa(p, tuoi)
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
                if thu_hoi_khoa_publish(&p) {
                    continue;
                }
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
/// thư mục đích của registry. **ST-1005**: dùng chung cho publish/pack/cache
/// (sparse cache/index, cache/downloads qua `ghi_cache_atomic`/`luu_cache`).
/// Best-effort tuyệt đối: lỗi đọc thư mục/metadata đều bỏ qua, không bao giờ
/// làm hỏng phiên đang chạy.
pub(super) fn don_tmp_publish(dir: &Path) {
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
    // **ST-1178** — khoá store toàn cục bao publish (VD-927 #4); không lồng với lock khác.
    let _khoa_store = super::store_lock::khoa_kho()?;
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
    if let Some(text) = doc_index_cu(&idx_p)? {
        let hong = |msg: String| {
            format!(
                "{}: Sparse Index `{}` hỏng ({msg}) — không ghi đè mất lịch sử",
                vis_diag::code(706),
                idx_p.display()
            )
        };
        let Value::Map(kv) = decode(&text).map_err(|e| hong(e.to_string()))? else {
            return Err(format!(
                "{}: Sparse Index `{}` không phải object",
                vis_diag::code(706),
                idx_p.display()
            ));
        };
        match vis_loader::lock_meta::lay(kv.as_slice(), "format") {
            Some(Value::Str(f)) if f == "vispkg-sparse2" => {}
            _ => return Err(hong("format phải vispkg-sparse2".to_string())),
        }
        match vis_loader::lock_meta::lay(kv.as_slice(), "name") {
            Some(Value::Str(n)) if n == &dg.name => {}
            _ => return Err(hong("name lệch gói đang publish".to_string())),
        }
        let Some(Value::List(ds)) = vis_loader::lock_meta::lay(kv.as_slice(), "versions") else {
            return Err(hong("thiếu mảng versions".to_string()));
        };
        for it in ds.iter() {
            let Value::Map(ik) = it else {
                return Err(hong("mục versions phải là object".to_string()));
            };
            let Some(vs) = vis_loader::lock_meta::lay_chuoi(ik.as_slice(), "version") else {
                return Err(hong("mục versions thiếu version".to_string()));
            };
            let Ok(ver) = Version::parse(&vs) else {
                return Err(hong(format!("version `{vs}` không hợp lệ")));
            };
            versions.push((ver, it.clone()));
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
    ghi_publish(&arc_p, &dg.bytes)?;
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
    ghi_publish(&idx_p, out.as_bytes())?;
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

    /// **ST-1002**: thay `st949_ghi_tmp_sync_rename_*` — publish nay đi qua helper retry
    /// dùng chung; giữ hai nhánh cũ: ghi thành công không còn tmp, rename lỗi dọn tmp
    /// và không chạm thư mục đích.
    #[test]
    fn st1002_ghi_publish_thanh_cong_va_don_tmp_khi_loi() {
        let d = tmp_dir("rename");
        let dest = d.join("a");
        ghi_publish(&dest, b"noi-dung").unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"noi-dung");
        // Đích là thư mục không rỗng ⇒ rename lỗi, tmp phải được dọn, thư mục nguyên vẹn.
        let dest_dir = d.join("b");
        std::fs::create_dir_all(&dest_dir).unwrap();
        std::fs::write(dest_dir.join("giu.txt"), b"x").unwrap();
        assert!(ghi_publish(&dest_dir, b"moi").is_err());
        assert_eq!(std::fs::read(dest_dir.join("giu.txt")).unwrap(), b"x");
        let con_tmp: Vec<String> = std::fs::read_dir(&d)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|t| t.contains(".tmp-"))
            .collect();
        assert!(con_tmp.is_empty(), "còn tmp mồ côi: {con_tmp:?}");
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
        // **ST-1002**: tên kiểu helper mới `.tmp-<pid>-<stamp>-<i>` của pid chết cũng bị dọn.
        let cu_moi = file("z.tar.gz.tmp-4294967295-123456789-3");
        std::fs::write(&cu_moi, b"cu").unwrap();
        let t = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 86400);
        let f = std::fs::OpenOptions::new().write(true).open(&cu).unwrap();
        f.set_modified(t).unwrap();
        drop(f);
        let f_moi = std::fs::OpenOptions::new()
            .write(true)
            .open(&cu_moi)
            .unwrap();
        f_moi.set_modified(t).unwrap();
        drop(f_moi);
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
        assert!(!cu_moi.exists(), "tmp kiểu helper mới pid chết phải bị dọn");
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
    /// **ST-1016** — thu hồi khoá publish pid chết bằng rename-steal; giữ khoá pid sống/thiếu pid.
    #[test]
    fn st1016_thu_hoi_khoa_publish_pid_chet() {
        let d = tmp_dir("lock-reclaim");
        let du_daid = if cfg!(target_os = "linux") {
            std::time::Duration::from_secs(3)
        } else {
            std::time::Duration::from_secs(86400 + 60)
        };
        let khoa = d.join("idx.json.publish-lock");
        std::fs::create_dir_all(&khoa).unwrap();
        std::fs::write(khoa.join("pid"), format!("{}\n", std::process::id())).unwrap();
        assert!(
            !thu_hoi_khoa_publish_duoi_khoa(&khoa, du_daid),
            "pid sống phải giữ khoá"
        );
        assert!(khoa.is_dir());
        std::fs::write(khoa.join("pid"), "4294967295").unwrap();
        assert!(
            thu_hoi_khoa_publish_duoi_khoa(&khoa, du_daid),
            "pid chết phải thu hồi được"
        );
        assert!(!khoa.exists(), "khoá cũ phải biến mất sau thu hồi");
        // Khoá mới < 2s hoặc thiếu pid => giữ.
        let khoa2 = d.join("idx2.json.publish-lock");
        std::fs::create_dir_all(&khoa2).unwrap();
        std::fs::write(khoa2.join("pid"), "4294967295").unwrap();
        assert!(!thu_hoi_khoa_publish_duoi_khoa(
            &khoa2,
            std::time::Duration::from_secs(1)
        ));
        let khoa3 = d.join("idx3.json.publish-lock");
        std::fs::create_dir_all(&khoa3).unwrap();
        assert!(!thu_hoi_khoa_publish_duoi_khoa(&khoa3, du_daid));
        // Khoá phụ thu hồi chỉ một tiến trình/thớt giành được tại một thời điểm.
        let g1 = giu_khoa_thu_hoi(&khoa3);
        assert!(g1.is_some());
        assert!(giu_khoa_thu_hoi(&khoa3).is_none());
        drop(g1);
        assert!(giu_khoa_thu_hoi(&khoa3).is_some());
        #[cfg(unix)]
        {
            let khoa4 = d.join("idx4.json.publish-lock");
            std::fs::create_dir_all(&khoa4).unwrap();
            assert!(std::process::Command::new("mkfifo")
                .arg(khoa4.join("pid"))
                .status()
                .unwrap()
                .success());
            assert!(
                !thu_hoi_khoa_publish_duoi_khoa(&khoa4, du_daid),
                "pid FIFO phải giữ khoá, không treo"
            );
            assert!(khoa4.is_dir());
        }
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn st1066_doc_index_cu_giu_tien_to_va_tu_choi_khong_thuong() {
        let d = tmp_dir("idx");
        let p = d.join("index.json");
        assert!(doc_index_cu(&p).unwrap().is_none());
        std::fs::write(&p, b"{}").unwrap();
        assert_eq!(doc_index_cu(&p).unwrap().as_deref(), Some("{}"));
        std::fs::write(&p, b"\xff\xfe").unwrap();
        let e = doc_index_cu(&p).unwrap_err();
        assert!(e.contains("không đọc được index"), "{e}");
        let big = d.join("big.json");
        let f = std::fs::File::create(&big).unwrap();
        f.set_len(MAX_INDEX as u64 + 1).unwrap();
        drop(f);
        let e2 = doc_index_cu(&big).unwrap_err();
        assert!(e2.contains("không đọc được index"), "{e2}");
        assert!(e2.contains("vượt giới hạn"), "{e2}");
        #[cfg(unix)]
        {
            let fifo = d.join("fifo");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            let e3 = doc_index_cu(&fifo).unwrap_err();
            assert!(e3.contains("tệp thường"), "{e3}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
