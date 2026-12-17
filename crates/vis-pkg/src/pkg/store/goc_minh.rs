// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1239** — xoá cây/kiểm thư mục/known-roots tách cơ cấu từ `store.rs`.
use super::*;

/// Xoá cây/symlink an toàn kể cả thư mục chỉ đọc (dùng cho GC / dọn tmp / đổi vendor).
pub fn xoa_cay(p: &Path) -> std::io::Result<()> {
    let meta = match std::fs::symlink_metadata(p) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    if meta.file_type().is_symlink() {
        return std::fs::remove_file(p);
    }
    if meta.file_type().is_dir() {
        chmod(p, 0o755);
        if let Ok(rd) = std::fs::read_dir(p) {
            for e in rd.flatten() {
                let _ = xoa_cay(&e.path());
            }
        }
        std::fs::remove_dir_all(p)
    } else {
        chmod(p, 0o644);
        std::fs::remove_file(p)
    }
}

/// Kiểm toàn vẹn thư mục gói theo `tree_sha256` + `.vis-tree.sha256` (nếu có).
pub fn kiem_thu_muc(
    root: &Path,
    tree_mong: &str,
    name: &str,
    version: &str,
) -> Result<usize, String> {
    if !la_thu_muc_that(root) {
        return Err(format!(
            "`{}@{}`: `{}` không phải thư mục thật (hoặc là symlink)",
            name,
            version,
            root.display()
        ));
    }
    let marker = doc_tep_co_tran(&root.join(".vis-tree.sha256"), 4096)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .ok_or_else(|| {
            format!(
                "`{}@{}`: thiếu `.vis-tree.sha256` trong `{}`",
                name,
                version,
                root.display()
            )
        })?;
    if marker.trim() != tree_mong {
        return Err(format!(
            "`{}@{}`: `.vis-tree.sha256` lệch vis.lock",
            name, version
        ));
    }
    let ds = liet_ke_tat(root)?;
    let mut cap = Vec::with_capacity(ds.len());
    for rel in &ds {
        let bytes = doc_tep_co_tran(&root.join(rel), archive::MAX_TAR)
            .map_err(|e| format!("không đọc được `{rel}` của `{name}@{version}`: {e}"))?;
        let text = chuan_hoa(&bytes)?;
        cap.push((rel.clone(), bam_noi_dung(&text)));
    }
    let thuc = bam_cay_v2(&cap);
    if thuc != tree_mong {
        return Err(format!(
            "`{name}@{version}` bị sửa: `tree_sha256` lệch vis.lock (VS0707)"
        ));
    }
    Ok(ds.len())
}

/// Đường dẫn tương đối `to` so với `from` (dùng `/`, có `..` nếu cần).
pub fn duong_tuong_doi(from: &Path, to: &Path) -> String {
    let f = std::fs::canonicalize(from).unwrap_or_else(|_| from.to_path_buf());
    let t = std::fs::canonicalize(to).unwrap_or_else(|_| to.to_path_buf());
    let fc: Vec<Component> = f.components().collect();
    let tc: Vec<Component> = t.components().collect();
    let mut i = 0;
    while i < fc.len() && i < tc.len() && fc[i] == tc[i] {
        i += 1;
    }
    let mut out: Vec<String> = Vec::new();
    for _ in i..fc.len() {
        out.push("..".to_string());
    }
    for c in &tc[i..] {
        out.push(c.as_os_str().to_string_lossy().to_string());
    }
    if out.is_empty() {
        ".".to_string()
    } else {
        out.join("/")
    }
}

/// **ST-896** — mã hoá dòng `known-roots` chứa newline/CR hoặc bị trim khác đi bằng `hex:`.
pub(super) fn ma_hoa_dong(dong: &str) -> String {
    if dong.contains(['\n', '\r']) || dong != dong.trim() {
        format!("hex:{}", crate::pkg_sig::hex_ma(dong.as_bytes()))
    } else {
        dong.to_string()
    }
}

/// **ST-896** — giải mã danh sách dòng `known-roots` (tương thích dòng thường cũ).
pub(super) fn giai_ma_cac_dong(txt: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in txt.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if let Some(h) = t.strip_prefix("hex:") {
            if h.is_empty() || h.len() % 2 != 0 {
                continue;
            }
            if let Ok(b) = crate::pkg_sig::hex_giai(h, h.len() / 2) {
                if let Ok(s) = String::from_utf8(b) {
                    if !s.is_empty() {
                        out.push(s);
                    }
                }
            }
        } else {
            out.push(t.to_string());
        }
    }
    out
}

/// **ST-883** — ghi nhớ dự án đã dùng Global Store để `gc` giữ gói còn được tham chiếu.
/// **ST-1190 (VD-927 #4)**: lấy khoá store để không đua đọc-nối với GC/tiến trình khác;
/// best-effort (lỗi khoá thì bỏ qua, không làm hỏng lệnh gọi).
pub fn ghi_nhan_goc_du_an(goc: &Path) -> Result<(), String> {
    let _khoa = super::super::store_lock::khoa_kho()?;
    ghi_nhan_goc_du_an_duoi_khoa(goc);
    Ok(())
}

/// Như [`ghi_nhan_goc_du_an`] khi caller **đã** giữ khoá store (tránh lấy khoá lồng).
pub fn ghi_nhan_goc_du_an_duoi_khoa(goc: &Path) {
    let canon = std::fs::canonicalize(goc).unwrap_or_else(|_| goc.to_path_buf());
    ghi_nhan_goc_vao(&home::store_known_roots(), &canon.to_string_lossy());
}

/// **ST-1014**: ghi một dòng vào tệp known-roots, từ chối nếu đích là symlink
/// (không ghi xuyên link trồng sẵn — đồng bộ bất biến ST-994/1002).
pub(super) fn ghi_nhan_goc_vao(p: &Path, raw: &str) {
    if let Ok(md) = std::fs::symlink_metadata(p) {
        if md.file_type().is_symlink() || !md.file_type().is_file() {
            return;
        }
    }
    if let Ok(b) = doc_tep_co_tran(p, 1024 * 1024) {
        if let Ok(txt) = String::from_utf8(b) {
            if giai_ma_cac_dong(&txt).iter().any(|x| x == raw) {
                return;
            }
        }
    }
    let dong = ma_hoa_dong(raw);
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)
    {
        let _ = writeln!(f, "{dong}");
    }
}

/// Đọc danh sách gốc dự án đã biết.
pub fn doc_goc_du_an() -> Vec<PathBuf> {
    doc_tep_co_tran(&home::store_known_roots(), 1024 * 1024)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .map(|t| {
            giai_ma_cac_dong(&t)
                .into_iter()
                .map(PathBuf::from)
                .collect()
        })
        .unwrap_or_default()
}

/// **ST-1178** — lắp store + ghi `vis.lock` trong cùng khoá store để GC không thể xoá gói
/// mới lắp trước khi lock dự án trỏ tới. Nếu `ghi_lock` lỗi, gói mới vẫn nằm trong store
/// (bất biến, không nguy hại; GC dọn khi không còn lock tham chiếu).
pub fn cai_va_ghi_lock(
    cwd: &Path,
    kq: &super::super::nguon::KetQuaGiai,
    ghi_lock: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let _khoa = super::super::store_lock::khoa_kho()?;
    cai_noi_dung_duoi_khoa(kq)?;
    ghi_lock(cwd)
}
