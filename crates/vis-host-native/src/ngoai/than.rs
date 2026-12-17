// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1239** — helper handle/duyệt cây/chép tệp tách cơ cấu từ `ngoai.rs`.
use super::*;

/// **ST-137 (VD-141)**: mở tệp **một lần**, lấy **đường dẫn thật của chính handle** rồi **đọc từ
/// handle** — trả nội dung + danh tính + [`DuongDanHandle`].
///
/// Thứ tự có chủ ý: lấy đường dẫn handle **trước** khi đọc nội dung ⇒ `/proc` lỗi/không mount thì
/// **từ chối ngay** (`KhongLayDuoc`), **không** kéo nội dung ngoài vùng cấp vào bộ nhớ và **không**
/// quay về cách cũ (kiểm theo tên).
///
/// `goc_proc` = `/proc/self/fd` ở production; **tham số hoá** để test được nhánh "không đọc được
/// `/proc`" mà không cần unmount procfs.
pub(crate) fn doc_theo_handle(p: &str, goc_proc: &Path) -> Result<DocQuaHandle, String> {
    let loi = |e: std::io::Error| format!("không đọc được `{p}`: {e}");
    let mut f = mo_tep_thuong(p).map_err(loi)?;
    #[cfg(unix)]
    let danh_tinh = {
        use std::os::unix::fs::MetadataExt;
        let md = f.metadata().map_err(loi)?;
        (md.dev(), md.ino())
    };
    #[cfg(not(unix))]
    let danh_tinh = {
        f.metadata().map_err(loi)?;
        (0u64, 0u64)
    };
    let duong_dan = duong_dan_cua_handle(&f, goc_proc);
    let bytes = doc_tep_tu_file(&mut f, MAX_DOC_FS).map_err(loi)?;
    let noi_dung = String::from_utf8(bytes)
        .map_err(|_| format!("không đọc được `{p}`: stream did not contain valid UTF-8"))?;
    Ok(DocQuaHandle {
        noi_dung,
        danh_tinh,
        duong_dan,
    })
}

/// Linux: `/proc/self/fd/<fd>` là đường dẫn **thật** của vật đã mở (kernel giải hết symlink).
#[cfg(target_os = "linux")]
pub(super) fn duong_dan_cua_handle(f: &std::fs::File, goc_proc: &Path) -> DuongDanHandle {
    use std::os::fd::AsRawFd;
    let lien_ket = goc_proc.join(f.as_raw_fd().to_string());
    match std::fs::read_link(&lien_ket) {
        Ok(p) => DuongDanHandle::Co(p),
        Err(e) => {
            DuongDanHandle::KhongLayDuoc(format!("không đọc được `{}`: {e}", lien_ket.display()))
        }
    }
}

/// Nền **không có** `/proc` (macOS): std an toàn **không** có primitive fd→path —
/// `read_link("/dev/fd/N")` trả `EINVAL`, `canonicalize("/dev/fd/N")` trả đường dẫn giả của
/// `fdesc`, `fcntl(F_GETPATH)` cần `libc`/`unsafe` (ngoài VS2) ⇒ `KhongCo`: tầng quyền giữ bước
/// xác nhận của ST-124 (đo **0/50 000**), ghi thành nợ ở ST-137.
#[cfg(all(unix, not(target_os = "linux")))]
pub(super) fn duong_dan_cua_handle(_f: &std::fs::File, _goc_proc: &Path) -> DuongDanHandle {
    DuongDanHandle::KhongCo
}

#[cfg(not(unix))]
pub(super) fn duong_dan_cua_handle(_f: &std::fs::File, _goc_proc: &Path) -> DuongDanHandle {
    DuongDanHandle::KhongCo
}

/// **VD-268**: một cấp của `walk` — đọc tên + loại mục (**không** theo symlink), sắp theo byte,
/// rồi in mục và đệ quy vào thư mục. `tuong_doi` là tiền tố tương đối (rỗng ở root).
pub(super) fn duyet_de_quy(
    goc: &Path,
    tuong_doi: &str,
    ra: &mut Vec<String>,
) -> Result<(), String> {
    let hien = goc.display();
    let rd = std::fs::read_dir(goc).map_err(|e| format!("không đọc được thư mục `{hien}`: {e}"))?;
    let mut muc: Vec<(String, bool, bool)> = Vec::new();
    for e in rd {
        let e = e.map_err(|x| format!("lỗi đọc mục trong `{hien}`: {x}"))?;
        let ft = e
            .file_type()
            .map_err(|x| format!("lỗi đọc loại mục trong `{hien}`: {x}"))?;
        muc.push((
            e.file_name().to_string_lossy().to_string(),
            ft.is_dir(),
            ft.is_symlink(),
        ));
    }
    muc.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    for (ten, la_thu_muc, la_symlink) in muc {
        // **VD-268**: symlink không được in và không được đệ quy ⇒ không thể đi ra ngoài root
        // hoặc lặp vô hạn.
        if la_symlink {
            continue;
        }
        let rel = if tuong_doi.is_empty() {
            ten.clone()
        } else {
            format!("{tuong_doi}/{ten}")
        };
        if la_thu_muc {
            ra.push(format!("{rel}/"));
            duyet_de_quy(&goc.join(&ten), &rel, ra)?;
        } else {
            // Tệp thường **và** mục đặc biệt (fifo/socket/…) — chỉ in tên, không đi xuống.
            ra.push(rel);
        }
    }
    Ok(())
}

/// **VD-269**: `symlink_metadata` của một đường dẫn phải là **tệp thường** và **không** phải
/// symlink (không đi theo link). `vai` chỉ dùng để dựng thông điệp ("chép"/"đổi tên").
pub(super) fn metadata_tep_thuong(p: &str, vai: &str) -> Result<std::fs::Metadata, String> {
    let md = std::fs::symlink_metadata(p).map_err(|e| format!("không {vai} được `{p}`: {e}"))?;
    if md.file_type().is_symlink() {
        return Err(format!(
            "không {vai} được `{p}`: là symlink (không đi theo symlink)"
        ));
    }
    if !md.is_file() {
        return Err(format!("không {vai} được `{p}`: không phải tệp thường"));
    }
    Ok(md)
}

/// **VD-269**: đích phải **chưa tồn tại** — mọi thứ đã có (tệp/thư mục/symlink) đều bị từ chối.
/// Chỉ `NotFound` mới là "chưa có"; lỗi khác (vd thiếu quyền đọc thư mục cha) là `Err`, **không**
/// được coi là trống.
pub(super) fn kiem_dich_chua_co(to: &str, vai: &str) -> Result<(), String> {
    match std::fs::symlink_metadata(to) {
        Ok(_) => Err(format!("không {vai} được `{to}`: đích đã tồn tại")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("không {vai} được `{to}`: {e}")),
    }
}

/// **VD-269**: chép **từng byte** `from` → `to` (không UTF-8), **chỉ tệp thường**, không theo
/// symlink ở **cả hai** đầu, **không** ghi đè đích.
///
/// Đích được tạo bằng `create_new` (**O_CREAT|O_EXCL**) ⇒ kể cả khi một symlink/tệp xuất hiện ở
/// đích **sau** bước kiểm, lời gọi vẫn thất bại thay vì ghi đè. Nguồn được `lstat` rồi mở; trên
/// Unix còn so `(dev, ino)` của **handle** với `lstat` để thu hẹp khe đổi tệp giữa hai syscall.
/// Khe đua **còn lại** của rename-style (đổi tên tệp nguồn nhiều lần) là giới hạn chung của std an
/// toàn, không có `unsafe`/`libc` — ghi ở báo cáo.
///
/// Nếu ghi dở rồi lỗi, tệp đích **vừa tạo** được xoá (best effort) để không để lại tệp cụt.
pub(super) fn chep_tep(from: &str, to: &str) -> Result<(), String> {
    use std::io::Write as _;
    let md = metadata_tep_thuong(from, "chép")?;
    // **ST-1088**: dùng mở O_NONBLOCK + kiểm tệp thường trên handle (đóng khe metadata→open
    // trước FIFO, cùng khuôn ST-1042).
    let mut nguon = mo_tep_thuong(from).map_err(|e| format!("không chép được `{from}`: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let md_handle = nguon
            .metadata()
            .map_err(|e| format!("không chép được `{from}`: {e}"))?;
        if (md_handle.dev(), md_handle.ino()) != (md.dev(), md.ino()) || !md_handle.is_file() {
            return Err(format!(
                "không chép được `{from}`: tệp nguồn bị thay đổi trong khi mở"
            ));
        }
    }
    #[cfg(not(unix))]
    {
        let _ = md;
        if !nguon
            .metadata()
            .map_err(|e| format!("không chép được `{from}`: {e}"))?
            .is_file()
        {
            return Err(format!("không chép được `{from}`: không phải tệp thường"));
        }
    }
    kiem_dich_chua_co(to, "chép")?;
    let mut dich = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(to)
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                format!("không chép được `{to}`: đích đã tồn tại")
            } else {
                format!("không chép được `{to}`: {e}")
            }
        })?;
    if let Err(e) = std::io::copy(&mut nguon, &mut dich).and_then(|_| dich.flush()) {
        drop(dich);
        let _ = std::fs::remove_file(to);
        return Err(format!("không chép được `{from}` → `{to}`: {e}"));
    }
    Ok(())
}

/// **VD-269**: đổi tên **cùng hệ tệp** `from` → `to`, chỉ tệp thường, không theo symlink, **từ
/// chối đích đã tồn tại** để không phụ thuộc ngữ nghĩa ghi đè của Unix.
///
/// Kiểm-rồi-`rename` có khe đua hẹp: đích xuất hiện **sau** bước kiểm thì `rename` của OS có thể
/// ghi đè. `renameat2(RENAME_NOREPLACE)` cần `libc`/`unsafe` (ngoài VS2) nên chưa dùng — ghi nợ ở
/// báo cáo; trên Linux, tệp nguồn vẫn được `lstat` trước khi đổi tên.
pub(super) fn doi_ten_tep(from: &str, to: &str) -> Result<(), String> {
    metadata_tep_thuong(from, "đổi tên")?;
    kiem_dich_chua_co(to, "đổi tên")?;
    std::fs::rename(from, to).map_err(|e| format!("không đổi tên được `{from}` → `{to}`: {e}"))
}

/// **ST-762a (VD-796)**: thay thế tệp đích (ghi đè). Nguồn phải là tệp thường; đích đã có phải
/// là tệp thường (symlink/thư mục ⇒ `Err`). Unix: `rename` ghi đè **nguyên tử**; Windows:
/// `std::fs::rename` từ chối đích tồn tại nên xoá trước (không nguyên tử — đã ghi trong docs).
pub(super) fn thay_the_tep(from: &str, to: &str) -> Result<(), String> {
    metadata_tep_thuong(from, "thay thế")?;
    match std::fs::symlink_metadata(to) {
        Ok(md) if md.file_type().is_symlink() => {
            return Err(format!(
                "không thay thế được `{to}`: là symlink (không đi theo)"
            ));
        }
        Ok(md) if !md.is_file() => {
            return Err(format!("không thay thế được `{to}`: không phải tệp thường"));
        }
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("không thay thế được `{to}`: {e}")),
    }
    #[cfg(windows)]
    if std::fs::symlink_metadata(to).is_ok() {
        std::fs::remove_file(to).map_err(|e| format!("không thay thế được `{to}`: {e}"))?;
    }
    std::fs::rename(from, to).map_err(|e| format!("không thay thế được `{from}` → `{to}`: {e}"))
}

/// **VD-270 (mkdir-all)**: tạo **đệ quy** mọi thành phần còn thiếu của `p`, **không đi theo
/// symlink** ở **bất kỳ** thành phần nào (kể cả đích cuối). Mỗi tiền tố được kiểm bằng
/// `symlink_metadata`:
///
/// - chưa có ⇒ `create_dir` (một cấp; đua `AlreadyExists` được kiểm lại);
/// - đã là thư mục thật ⇒ đi tiếp (đích cuối đã là thư mục ⇒ `Ok`, idempotent);
/// - là symlink hoặc tệp/loại khác ⇒ `Err` **dữ liệu** (không tạo gì thêm).
///
/// Khác `std::fs::create_dir_all` ở đúng điểm **symlink**: bản std đi theo symlink tới thư mục;
/// bản này **từ chối** để không ghi ra ngoài đường dẫn người dùng đã nêu. Đường dẫn rỗng ⇒ `Err`.
/// Không tự kiểm `cap[Dir]` — việc đó do `FsGuard` làm **trước** khi gọi host này.
pub(super) fn tao_thu_muc_de_quy(p: &str) -> Result<(), String> {
    if p.is_empty() {
        return Err("đường dẫn rỗng".to_string());
    }
    let mut hien_tai = PathBuf::new();
    for thanh in Path::new(p).components() {
        hien_tai.push(thanh);
        match std::fs::symlink_metadata(&hien_tai) {
            Ok(md) => {
                if md.file_type().is_symlink() {
                    return Err(format!(
                        "`{}` là symlink (không đi theo)",
                        hien_tai.display()
                    ));
                }
                if !md.is_dir() {
                    return Err(format!(
                        "`{}` đã tồn tại và không phải thư mục",
                        hien_tai.display()
                    ));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                match std::fs::create_dir(&hien_tai) {
                    Ok(()) => {}
                    // Đua với tiến trình khác: mục vừa xuất hiện vẫn phải là thư mục thật.
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                        let md = std::fs::symlink_metadata(&hien_tai)
                            .map_err(|e| format!("`{}`: {e}", hien_tai.display()))?;
                        if md.file_type().is_symlink() || !md.is_dir() {
                            return Err(format!(
                                "`{}` đã tồn tại và không phải thư mục",
                                hien_tai.display()
                            ));
                        }
                    }
                    Err(e) => return Err(format!("`{}`: {e}", hien_tai.display())),
                }
            }
            Err(e) => return Err(format!("`{}`: {e}", hien_tai.display())),
        }
    }
    Ok(())
}

/// **ST-874 (VD-898)** — đọc dòng lười bằng `BufReader<File>`: mỗi pull đọc đủ một dòng,
/// bỏ `\n` rồi `\r` cuối dòng — cùng ngữ nghĩa [`vis_core::host::chia_dong`].
pub(crate) struct FileLines {
    pub(super) reader: std::io::BufReader<std::fs::File>,
}
