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
pub(super) fn xuat_fmt_diff(
    ds: &[std::path::PathBuf],
    opts: vis_fmt::FmtOptions,
    lang: vis_diag::Lang,
) -> ExitCode {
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
                let cau = cau_loi_fmt(&e, lang);
                eprintln!(
                    "# {}: {}",
                    path.display(),
                    dong_chan_doan(e.code, e.line, e.col, &cau)
                );
            }
            KetQuaDoc::DocLoi(e) => {
                co_loi = true;
                eprintln!("# {}: {}", path.display(), cau_doc_loi(&e, lang));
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
    // **ST-1172**: helper fsio chung (O_NONBLOCK + kiểm handle + trần), giữ thông điệp cũ.
    vis_core::host::fsio::doc_chuoi_thuong_co_tran(p, max as u64, false)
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

/// Ngôn ngữ cho loạt tệp: mốc là tệp đầu (nếu có), không thì cwd.
pub(super) fn lang_seg(ds: &[std::path::PathBuf], cli: Option<vis_diag::Lang>) -> vis_diag::Lang {
    let moc = ds
        .first()
        .map(|p| p.as_path())
        .unwrap_or_else(|| std::path::Path::new("."));
    giai_quyet_lang_fmt(cli, moc)
}

/// **ST-1220** — câu chẩn đoán của `FmtError` theo `lang`. Mọi chẩn đoán lexer/parser hiện
/// tại đều `msg_id: None` (kiểm chứng: hai constructor trong `vis-syntax` hardcode `None`),
/// nên dùng đường như `check`/`run`: không mẫu ⇒ câu ngắn sổ mã bản địa (non-Vi mất chi tiết),
/// `Vi` giữ nguyên văn byte-identical. Khi có `MsgId` lex/parse đầu tiên, mở rộng `FmtError`
/// mang mẫu+tham số ở lát đó.
/// **ST-1238** — câu lỗi đọc tệp của `fmt` theo `lang` (trước đây hardcode tiếng Việt,
/// kể cả ở `--lang en`): `Vi` giữ nguyên "không đọc được: …", non-Vi dùng mẫu
/// `IoReadError` sẵn có (VS0201) với chi tiết lỗi gốc.
pub(super) fn cau_doc_loi(detail: &str, lang: vis_diag::Lang) -> String {
    let fb = format!("không đọc được: {detail}");
    if lang == vis_diag::Lang::Vi {
        return fb;
    }
    match vis_diag::lookup(201) {
        Some(code) => vis_diag::render_chi_tiet(
            code,
            Some(vis_diag::MsgId::IoReadError),
            &[detail.to_string()],
            lang,
            &fb,
        ),
        None => fb,
    }
}

pub(super) fn cau_loi_fmt(e: &vis_fmt::FmtError, lang: vis_diag::Lang) -> String {
    if lang == vis_diag::Lang::Vi {
        return e.message.clone();
    }
    match vis_diag::lookup_str(e.code) {
        Some(code) => vis_diag::render_chi_tiet(code, None, &[], lang, &e.message),
        None => e.message.clone(),
    }
}

/// **ST-1220** — `--lang` của `vis fmt`: `--lang > VIS_LANG > [diagnostics] lang > vi`.
pub(super) fn lang_fmt_tu(args: &[String]) -> Result<Option<vis_diag::Lang>, ()> {
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--lang" {
            return args
                .get(i + 1)
                .and_then(|v| vis_diag::Lang::parse(v))
                .map(Some)
                .ok_or(());
        }
        if let Some(v) = a.strip_prefix("--lang=") {
            return vis_diag::Lang::parse(v).map(Some).ok_or(());
        }
        i += 1;
    }
    Ok(None)
}

pub(super) fn giai_quyet_lang_fmt(
    cli: Option<vis_diag::Lang>,
    moc: &std::path::Path,
) -> vis_diag::Lang {
    if let Some(l) = cli {
        return l;
    }
    if let Some(l) = std::env::var("VIS_LANG")
        .ok()
        .and_then(|v| vis_diag::Lang::parse(&v))
    {
        return l;
    }
    let abs = if moc.is_absolute() {
        moc.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|d| d.join(moc))
            .unwrap_or_else(|_| moc.to_path_buf())
    };
    crate::cli::check::lang_tu_duong(&abs).unwrap_or(vis_diag::Lang::Vi)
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
