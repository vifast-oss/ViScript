// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.5)** — `vis pkg gc`: dọn gói trong `$VIS_HOME/store/pkg/` không còn
//! `vis.lock` nào tham chiếu và dọn `store/tmp` mồ côi.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use vis_loader::home;

use super::store::xoa_cay;

pub fn lenh(args: &[String]) -> Result<(), String> {
    let mut dry = false;
    let mut roots: Vec<PathBuf> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dry-run" => dry = true,
            "--root" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    return Err("`gc --root` cần <dir>".to_string());
                };
                roots.push(PathBuf::from(v));
            }
            a => return Err(format!("`gc`: đối số lạ `{a}`")),
        }
        i += 1;
    }
    if roots.is_empty() {
        roots.push(std::env::current_dir().map_err(|e| format!("cwd: {e}"))?);
    }
    // **ST-1178**: một khoá store bao toàn bộ đọc lock/known-roots + quét/xoá pkg/tmp.
    let _khoa_store = super::store_lock::khoa_kho()?;
    // **ST-883**: quét thêm mọi dự án đã từng dùng Global Store để không xoá gói còn được
    // `vis.lock` của dự án khác tham chiếu khi người dùng chỉ định `--root` một dự án.
    let mut tat_ca: Vec<PathBuf> = Vec::new();
    for r in roots.into_iter().chain(super::store::doc_goc_du_an()) {
        let canon = std::fs::canonicalize(&r).unwrap_or(r);
        if !tat_ca.iter().any(|x| x == &canon) {
            tat_ca.push(canon);
        }
    }
    let mut giu: BTreeSet<String> = BTreeSet::new();
    let mut co_lock = false;
    for r in &tat_ca {
        let lock = r.join("vis.lock");
        // **ST-1119**: mục lock hiện hữu (FIFO/thư mục/symlink hỏng) phải fail-closed qua
        // doc_lock, không bị bỏ qua như `is_file()` cũ rồi dọn nhầm gói của dự án đó.
        if lock.symlink_metadata().is_err() {
            continue;
        }
        co_lock = true;
        let khoa = super::lock_meta::doc_lock(&lock, true).map_err(|e| {
            format!(
                "{}: `vis.lock` tại `{}` hỏng: {e} — sửa lock hoặc xoá dự án khỏi `{}` trước khi chạy gc (từ chối dọn để tránh xoá nhầm gói còn dùng)",
                vis_diag::code(706),
                lock.display(),
                home::store_known_roots().display()
            )
        })?;
        for g in &khoa.goi {
            if let Some(t) = &g.tree_sha256 {
                giu.insert(home::ten_kho(&g.name, &g.version, t));
            }
        }
    }
    if !co_lock {
        return Err(format!(
            "{}: không tìm thấy `vis.lock` nào trong --root — từ chối dọn mù",
            vis_diag::code(706)
        ));
    }
    let pkg_dir = home::store_pkg();
    let mut xoa = 0usize;
    if pkg_dir.is_dir() {
        // **ST-1112**: duyệt streaming từng mục store, không collect+sort toàn bộ thư mục
        // trước khi dọn (tránh phình RAM với store nhiều gói/rác); thứ tự in không là hợp đồng.
        let rd =
            std::fs::read_dir(&pkg_dir).map_err(|e| format!("đọc `{}`: {e}", pkg_dir.display()))?;
        for e in rd.flatten() {
            let d = e.path();
            let Some(ten) = d.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if giu.contains(ten) {
                continue;
            }
            if vua_duoc_cai(&d) {
                if dry {
                    println!("giữ {ten} (vừa cài)");
                }
                continue;
            }
            if dry {
                println!("sẽ xoá {ten}");
            } else {
                xoa_cay(&d).map_err(|e| format!("không xoá được `{}`: {e}", d.display()))?;
                println!("đã xoá {ten}");
            }
            xoa += 1;
        }
    }
    let tmp_dir = home::store_tmp();
    if tmp_dir.is_dir() && !dry {
        if let Ok(rd) = std::fs::read_dir(&tmp_dir) {
            for e in rd.flatten() {
                let p = e.path();
                if tmp_con_song(&p) {
                    continue;
                }
                let _ = xoa_cay(&p);
            }
        }
    }
    println!(
        "vis pkg gc: {} gói{}",
        xoa,
        if dry { " (dry-run)" } else { " đã dọn" }
    );
    let _ = Path::new("");
    Ok(())
}

/// **ST-890** — gói có marker `.vis-tree.sha256` mà thư mục vừa được tạo/sửa (<60s) có thể là
/// `sync` đồng thời vừa rename xong trước khi ghi lock; GC chừa lượt này, lượt sau dọn tiếp.
fn vua_duoc_cai(p: &Path) -> bool {
    let marker = p.join(".vis-tree.sha256");
    let co_marker = std::fs::symlink_metadata(&marker)
        .map(|m| m.file_type().is_file())
        .unwrap_or(false);
    if !co_marker {
        return false;
    }
    let Ok(mt) = std::fs::symlink_metadata(p).and_then(|m| m.modified()) else {
        return true;
    };
    match std::time::SystemTime::now().duration_since(mt) {
        Ok(d) => d.as_secs() < 60,
        // mtime tương lai chỉ miễn trong cửa sổ lệch giờ nhỏ; +năm không được giữ vĩnh viễn.
        Err(e) => e.duration().as_secs() <= 120,
    }
}

/// **ST-1014** — non-Linux không dò được pid: giữ khi mtime tươi (< 24h) hoặc ở tương lai
/// (fail-safe giữ thừa hơn xoá nhầm tmp đang ghi; đối xứng `lenh_phat_hanh`).
#[cfg(any(test, not(target_os = "linux")))]
fn tmp_mtime_con_song(mt: std::time::SystemTime) -> bool {
    match mt.elapsed() {
        Ok(d) => d.as_secs() < 86400,
        Err(_) => true,
    }
}

/// **ST-883** — tmp đang được tiến trình còn sống giữ (`<pid>-<n>-<nano>`) thì không xoá.
fn tmp_con_song(p: &Path) -> bool {
    let Some(ten) = p.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    let Some(pid) = ten.split('-').next().and_then(|s| s.parse::<u32>().ok()) else {
        return false;
    };
    if pid == std::process::id() {
        return true;
    }
    #[cfg(target_os = "linux")]
    let song = Path::new("/proc").join(pid.to_string()).exists();
    #[cfg(not(target_os = "linux"))]
    let song = {
        let _ = pid;
        p.metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .map(tmp_mtime_con_song)
            .unwrap_or(true)
    };
    song
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn st1014_tmp_mtime_tuong_lai_duoc_giu_va_nguong_24h() {
        let now = std::time::SystemTime::now();
        assert!(tmp_mtime_con_song(now));
        assert!(tmp_mtime_con_song(
            now + std::time::Duration::from_secs(3600)
        ));
        assert!(!tmp_mtime_con_song(
            now - std::time::Duration::from_secs(86400 + 60)
        ));
    }
}
