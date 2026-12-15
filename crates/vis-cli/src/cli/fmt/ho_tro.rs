// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-324c** — helper của `vis fmt`, tách **nguyên văn** từ `cli/fmt.rs` (R1 headroom).

use super::*;

/// **VD-270**: một tệp trong `vis fmt --check --json` — `path`, `formatted`, `error`.
/// `None` ⇒ `"error":null`; `Some` ⇒ object lỗi với `code`/`line`/`col` **1-based**.
pub(super) fn tep_json(
    path: &str,
    formatted: bool,
    error: Option<(&str, u32, u32, &str)>,
) -> String {
    let mut s = format!(
        "{{\"path\":\"{}\",\"formatted\":{formatted},",
        json_esc::esc(path)
    );
    match error {
        None => s.push_str("\"error\":null}"),
        Some((code, line, col, message)) => {
            s.push_str("\"error\":{\"code\":\"");
            s.push_str(&json_esc::esc(code));
            s.push_str(&format!("\",\"line\":{line},\"col\":{col},\"message\":\""));
            s.push_str(&json_esc::esc(message));
            s.push_str("\"}}");
        }
    }
    s
}

/// **VD-270**: unified diff **một hunk** (common prefix/suffix) cho `--check --diff`.
/// Trả `None` nếu nội dung giống hệt; chỉ so theo dòng, không thêm timestamp.
pub(super) fn diff_dong(src: &str, moi: &str) -> Option<String> {
    if src == moi {
        return None;
    }
    let a: Vec<&str> = src.lines().collect();
    let b: Vec<&str> = moi.lines().collect();
    if a == b {
        // Chỉ khác newline cuối: hunk thay toàn bộ dòng để không im lặng.
        let mut s = format!("@@ -1,{} +1,{} @@\n", a.len(), b.len());
        for l in &a {
            s.push('-');
            s.push_str(l);
            s.push('\n');
        }
        for l in &b {
            s.push('+');
            s.push_str(l);
            s.push('\n');
        }
        return Some(s);
    }
    let mut pre = 0usize;
    while pre < a.len() && pre < b.len() && a[pre] == b[pre] {
        pre += 1;
    }
    let mut suf = 0usize;
    while suf < a.len() - pre && suf < b.len() - pre && a[a.len() - 1 - suf] == b[b.len() - 1 - suf]
    {
        suf += 1;
    }
    let old = &a[pre..a.len() - suf];
    let new = &b[pre..b.len() - suf];
    let start = pre + 1;
    let mut s = format!("@@ -{start},{} +{start},{} @@\n", old.len(), new.len());
    for l in old {
        s.push('-');
        s.push_str(l);
        s.push('\n');
    }
    for l in new {
        s.push('+');
        s.push_str(l);
        s.push('\n');
    }
    Some(s)
}

/// **VD-270**: `vis fmt --check --diff` — in unified diff cho từng tệp cần sửa.
pub(super) fn xuat_fmt_diff(ds: &[std::path::PathBuf], opts: vis_fmt::FmtOptions) -> ExitCode {
    let mut ra = String::new();
    let mut co_loi = false;
    let mut can_sua = false;
    for path in ds {
        match doc_va_dinh_dang(path, opts) {
            KetQuaDoc::Xong { src, moi, .. } => {
                if let Some(h) = diff_dong(&src, &moi) {
                    can_sua = true;
                    ra.push_str(&format!(
                        "--- {}\n+++ {}\n{}",
                        path.display(),
                        path.display(),
                        h
                    ));
                }
            }
            KetQuaDoc::ParseLoi(e) => {
                co_loi = true;
                eprintln!(
                    "# {}: {}",
                    path.display(),
                    dong_chan_doan(e.code, e.line, e.col, &e.message)
                );
            }
            KetQuaDoc::DocLoi(e) => {
                co_loi = true;
                eprintln!("# {}: không đọc được: {e}", path.display());
            }
        }
    }
    if !xuat_stdout(&ra) {
        return ExitCode::from(2);
    }
    ExitCode::from(if co_loi {
        2
    } else if can_sua {
        1
    } else {
        0
    })
}

/// **VD-270**: in **một** object JSON nén trên stdout rồi trả mã thoát đã chọn (0/1/2).
pub(super) fn xuat_fmt_json(entries: &[String], ok: bool, ma_thoat: u8) -> ExitCode {
    let body = format!("{{\"ok\":{ok},\"files\":[{}]}}\n", entries.join(","));
    if !xuat_stdout(&body) {
        return ExitCode::from(2);
    }
    ExitCode::from(ma_thoat)
}

/// **ST-1035** — trần stdin cho `fmt/check/run --stdin` (16 MiB) và helper đọc có trần.
pub(crate) const TRAN_STDIN_BYTES: usize = 16 * 1024 * 1024;

pub(crate) fn doc_tu_co_tran<R: std::io::Read>(mut r: R, max: usize) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut raw = Vec::new();
    r.by_ref().take((max as u64) + 1).read_to_end(&mut raw)?;
    if raw.len() > max {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("vượt trần {max} byte"),
        ));
    }
    Ok(raw)
}

pub(crate) fn doc_stdin_bytes(max: usize) -> std::io::Result<Vec<u8>> {
    doc_tu_co_tran(std::io::stdin().lock(), max)
}

/// **ST-1058** — đọc tệp nguồn UTF-8 có trần `max` byte: kiểm `metadata` trước khi mở
/// (FIFO/thiết bị bị loại không treo), rồi đọc handle bằng [`doc_tu_co_tran`] (`take(max+1)`).
/// Symlink→tệp thường được đi theo (đường dẫn người dùng truyền tường minh).
pub(crate) fn doc_tep_chuoi(p: &std::path::Path, max: usize) -> std::io::Result<String> {
    let md = std::fs::metadata(p)?;
    if !md.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    if md.len() > max as u64 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("vượt trần {max} byte"),
        ));
    }
    let f = std::fs::File::open(p)?;
    if !f.metadata().map(|m| m.is_file()).unwrap_or(false) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    let b = doc_tu_co_tran(f, max)?;
    String::from_utf8(b).map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        )
    })
}

/// **ST-1031** — ghi đè tệp nguyên tử (tmp `create_new` + fsync + rename + fsync cha),
/// giữ quyền cũ và đi theo symlink tường minh tới đích thật (không tạo cửa sổ tệp cụt).
pub(crate) fn ghi_tep_nguyen_tu(path: &std::path::Path, data: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let dest = match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => {
            std::fs::canonicalize(path).map_err(|e| format!("không phân giải được symlink: {e}"))?
        }
        _ => path.to_path_buf(),
    };
    let quyen_cu = std::fs::metadata(&dest).ok().map(|m| m.permissions());
    let dir = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));
    let ten = dest
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "tep".to_string());
    let nano = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut tmp = None;
    for thu in 0..8u32 {
        let cand = dir.join(format!(".{ten}.tmp-{}-{nano}-{thu}", std::process::id()));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&cand)
        {
            Ok(mut f) => {
                let kq = f.write_all(data).and_then(|_| f.sync_all());
                drop(f);
                if let Err(e) = kq {
                    let _ = std::fs::remove_file(&cand);
                    return Err(format!("ghi tệp tạm: {e}"));
                }
                if let Some(q) = quyen_cu.clone() {
                    let _ = std::fs::set_permissions(&cand, q);
                }
                tmp = Some(cand);
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("tạo tệp tạm: {e}")),
        }
    }
    let Some(tmp) = tmp else {
        return Err("không tạo được tệp tạm sau 8 lần".to_string());
    };
    if let Err(e) = std::fs::rename(&tmp, &dest) {
        if dest.exists() {
            let _ = std::fs::remove_file(&dest);
            if std::fs::rename(&tmp, &dest).is_ok() {
                if let Ok(d) = std::fs::File::open(dir) {
                    let _ = d.sync_all();
                }
                return Ok(());
            }
        }
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("đổi tên: {e}"));
    }
    if let Ok(d) = std::fs::File::open(dir) {
        let _ = d.sync_all();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn st1031_ghi_tep_nguyen_tu_khong_sot_tmp_va_giu_symlink() {
        let d = std::env::temp_dir().join(format!("vis-ho-tro-1031-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("a.vis");
        ghi_tep_nguyen_tu(&p, b"mot").unwrap();
        ghi_tep_nguyen_tu(&p, b"hai").unwrap();
        assert_eq!(std::fs::read(&p).unwrap(), b"hai");
        let sot: Vec<_> = std::fs::read_dir(&d)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
            .collect();
        assert!(sot.is_empty(), "sót tmp: {sot:?}");
        #[cfg(unix)]
        {
            let dich = d.join("dich.vis");
            std::fs::write(&dich, b"cu").unwrap();
            let link = d.join("link.vis");
            std::os::unix::fs::symlink(&dich, &link).unwrap();
            ghi_tep_nguyen_tu(&link, b"moi").unwrap();
            let md = std::fs::symlink_metadata(&link).unwrap();
            assert!(md.file_type().is_symlink(), "phải giữ symlink");
            assert_eq!(std::fs::read(&dich).unwrap(), b"moi");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn st1035_doc_tu_co_tran_dung_bien() {
        let ok = doc_tu_co_tran(std::io::Cursor::new(b"12345".to_vec()), 5).unwrap();
        assert_eq!(ok, b"12345");
        let e = doc_tu_co_tran(std::io::Cursor::new(b"123456".to_vec()), 5).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidData);
    }
    #[test]
    fn st1058_doc_tep_chuoi_tran_va_loai_tep() {
        let d = std::env::temp_dir().join(format!("vis-ho-tro-1058-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("a.vis");
        std::fs::write(&p, b"12345").unwrap();
        assert_eq!(doc_tep_chuoi(&p, 5).unwrap(), "12345");
        assert!(doc_tep_chuoi(&p, 4)
            .unwrap_err()
            .to_string()
            .contains("vượt trần"));
        #[cfg(unix)]
        {
            let fifo = d.join("fifo");
            assert!(std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success());
            let e = doc_tep_chuoi(&fifo, 100).unwrap_err();
            assert!(e.to_string().contains("tệp thường"), "{e}");
            let link = d.join("link.vis");
            std::os::unix::fs::symlink(&p, &link).unwrap();
            assert_eq!(doc_tep_chuoi(&link, 5).unwrap(), "12345");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
