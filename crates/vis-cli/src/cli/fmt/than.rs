// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1239** — helper đọc/định dạng/xuất của `vis fmt` tách cơ cấu từ `fmt.rs`.
use super::*;

/// **VD-270**: kết quả đọc + định dạng **một** tệp, dùng chung cho đường văn bản và `--json`
/// (không lặp lại logic chọn chế độ/so sánh).
pub(super) enum KetQuaDoc {
    /// Không đọc được tệp (I/O) — exit 2, JSON dùng `VS0201` như `vis check`.
    DocLoi(String),
    /// Formatter từ chối vì cú pháp/từ vựng — exit 2.
    ParseLoi(vis_fmt::FmtError),
    /// Đọc + định dạng xong; `formatted` = `moi == src`.
    Xong {
        src: String,
        moi: String,
        che_do: Mode,
    },
}

/// Đọc **một** tệp và gọi đúng formatter hiện có: `.vish` = chế độ lệnh, còn lại = script.
pub(super) fn doc_va_dinh_dang(path: &std::path::Path, opts: vis_fmt::FmtOptions) -> KetQuaDoc {
    let src = match ho_tro::doc_tep_chuoi(path, TRAN_STDIN_BYTES) {
        Ok(s) => s,
        Err(e) => return KetQuaDoc::DocLoi(e.to_string()),
    };
    let che_do = if path.extension().map(|x| x == "vish").unwrap_or(false) {
        Mode::Command
    } else {
        Mode::Script
    };
    match vis_fmt::format_mode_opts(&src, che_do, opts) {
        Ok(moi) => KetQuaDoc::Xong { src, moi, che_do },
        Err(e) => KetQuaDoc::ParseLoi(e),
    }
}

/// **VD-270**: `vis fmt --check --json` trên danh sách đã gom/sắp — một entry mỗi tệp theo đúng
/// thứ tự đó; thoát 2 nếu có lỗi đọc/cú pháp, ngược lại 1 nếu còn tệp cần sửa, 0 nếu sạch.
pub(super) fn xuat_fmt_json_tep(
    ds: &[std::path::PathBuf],
    opts: vis_fmt::FmtOptions,
    lang: vis_diag::Lang,
) -> ExitCode {
    let mut entries: Vec<String> = Vec::with_capacity(ds.len());
    let mut co_loi = false;
    let mut can_sua = false;
    for path in ds {
        let hien = path.display().to_string();
        match doc_va_dinh_dang(path, opts) {
            KetQuaDoc::Xong { src, moi, .. } => {
                let formatted = moi == src;
                if !formatted {
                    can_sua = true;
                }
                entries.push(tep_json(&hien, formatted, None));
            }
            KetQuaDoc::ParseLoi(e) => {
                co_loi = true;
                let cau = cau_loi_fmt(&e, lang);
                entries.push(tep_json(&hien, false, Some((e.code, e.line, e.col, &cau))));
            }
            KetQuaDoc::DocLoi(msg) => {
                co_loi = true;
                let msg = cau_doc_loi(&msg, lang);
                entries.push(tep_json(&hien, false, Some(("VS0201", 1, 1, &msg))));
            }
        }
    }
    let ma = if co_loi {
        2
    } else if can_sua {
        1
    } else {
        0
    };
    xuat_fmt_json(&entries, ma == 0, ma)
}

/// **VD-270**: `vis fmt --check --list` trên danh sách đã gom/sắp — in **đúng một** đường dẫn
/// mỗi dòng cho tệp cần sửa, không in gì khác; lỗi đọc/cú pháp ra stderr (luôn kèm tên tệp) và
/// làm mã thoát thành 2. Thứ tự do nơi gom quyết định: đối số theo thứ tự người dùng, trong mỗi
/// thư mục đã sắp đệ quy.
pub(super) fn xuat_fmt_list(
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
                if moi != src {
                    can_sua = true;
                    ra.push_str(&format!("{}\n", path.display()));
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
    let ma = if co_loi {
        2
    } else if can_sua {
        1
    } else {
        0
    };
    ExitCode::from(ma)
}

/// **VD-270**: dòng tổng hợp cố định của `--check --stat` — một dòng stdout, không gì khác.
pub(super) fn dong_fmt_stat(so_tep: usize, can_sua: usize, loi: usize) -> String {
    format!("fmt-check: {so_tep} tệp, {can_sua} cần sửa, {loi} lỗi\n")
}

/// **VD-270**: `vis fmt --check --stat` trên danh sách đã gom/sắp — đếm **N** tệp đã kiểm,
/// **M** tệp cần sửa, **K** lỗi đọc/cú pháp. Chỉ in đúng một dòng tổng hợp ra stdout; chi tiết
/// lỗi ra stderr (luôn kèm tên tệp). Exit 0 (M=K=0) / 1 (M>0, K=0) / 2 (K>0).
pub(super) fn xuat_fmt_stat(
    ds: &[std::path::PathBuf],
    opts: vis_fmt::FmtOptions,
    lang: vis_diag::Lang,
) -> ExitCode {
    let mut can_sua = 0usize;
    let mut loi = 0usize;
    for path in ds {
        match doc_va_dinh_dang(path, opts) {
            KetQuaDoc::Xong { src, moi, .. } => {
                if moi != src {
                    can_sua += 1;
                }
            }
            KetQuaDoc::ParseLoi(e) => {
                loi += 1;
                let cau = cau_loi_fmt(&e, lang);
                eprintln!(
                    "# {}: {}",
                    path.display(),
                    dong_chan_doan(e.code, e.line, e.col, &cau)
                );
            }
            KetQuaDoc::DocLoi(e) => {
                loi += 1;
                eprintln!("# {}: {}", path.display(), cau_doc_loi(&e, lang));
            }
        }
    }
    let ma = if loi > 0 {
        2
    } else if can_sua > 0 {
        1
    } else {
        0
    };
    if !xuat_stdout(&dong_fmt_stat(ds.len(), can_sua, loi)) {
        return ExitCode::from(2);
    }
    ExitCode::from(ma)
}

/// **VD-270**: biến thể `--stdin --check --stat` — N luôn = 1 (kể cả stdin rỗng); M/K là 0|1.
pub(super) fn xuat_fmt_stat_stdin(can_sua: bool, loi: bool) -> ExitCode {
    let m = if can_sua { 1 } else { 0 };
    let k = if loi { 1 } else { 0 };
    let ma = if loi {
        2
    } else if can_sua {
        1
    } else {
        0
    };
    if !xuat_stdout(&dong_fmt_stat(1, m, k)) {
        return ExitCode::from(2);
    }
    ExitCode::from(ma)
}
