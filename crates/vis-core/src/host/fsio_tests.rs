// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1241** — test `host/fsio.rs` tách cơ cấu ra tệp riêng trong `src/`.
use super::*;

#[test]
fn doc_tep_co_tran_kiem_handle_tran_va_fifo() {
    let d = std::env::temp_dir().join(format!("vis-core-fsio-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    let ok = d.join("ok");
    fs::write(&ok, b"abc").unwrap();
    assert_eq!(doc_tep_thuong_co_tran(&ok, 3, false).unwrap(), b"abc");
    assert!(doc_tep_thuong_co_tran(&ok, 2, false).is_err());
    let lon = d.join("lon");
    let f = File::create(&lon).unwrap();
    f.set_len(10).unwrap();
    drop(f);
    assert!(doc_tep_thuong_co_tran(&lon, 9, false).is_err());
    assert_eq!(doc_chuoi_thuong_co_tran(&ok, 3, false).unwrap(), "abc");
    #[cfg(unix)]
    {
        let link = d.join("link");
        std::os::unix::fs::symlink(&ok, &link).unwrap();
        assert!(doc_tep_thuong_co_tran(&link, 3, true).is_err());
        assert_eq!(doc_chuoi_thuong_co_tran(&link, 3, false).unwrap(), "abc");
        let fifo = d.join("fifo");
        assert!(std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success());
        assert!(doc_tep_thuong_co_tran(&fifo, 16, false).is_err());
    }
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn ghi_tep_atomic_ghi_de_khong_sot_tmp_va_giu_quyen() {
    let d = std::env::temp_dir().join(format!("vis-core-fsio-atomic-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    let dest = d.join("a.txt");
    ghi_tep_atomic(&dest, b"mot", true).unwrap();
    assert_eq!(fs::read(&dest).unwrap(), b"mot");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dest, fs::Permissions::from_mode(0o640)).unwrap();
        ghi_tep_atomic(&dest, b"hai", true).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"hai");
        let mode = fs::metadata(&dest).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o640, "phải giữ quyền đích cũ");
    }
    let sot: Vec<_> = fs::read_dir(&d)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
        .collect();
    assert!(sot.is_empty(), "sót tmp: {sot:?}");
    // Đích là thư mục ⇒ rename lỗi phải dọn tệp tạm, không rò.
    let bad = d.join("thu_muc");
    fs::create_dir(&bad).unwrap();
    assert!(ghi_tep_atomic(&bad, b"x", true).is_err());
    let sot: Vec<_> = fs::read_dir(&d)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().contains(".tmp-"))
        .collect();
    assert!(sot.is_empty(), "sót tmp sau lỗi rename: {sot:?}");
    let _ = fs::remove_dir_all(&d);
}

#[cfg(all(
    unix,
    any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )
))]
#[test]
fn mo_ghi_append_an_toan_khong_treo_fifo() {
    let d = std::env::temp_dir().join(format!("vis-core-fsio-append-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    let fifo = d.join("f");
    assert!(std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap()
        .success());
    // Mở ghi FIFO với O_NONBLOCK fail ngay ENXIO (không treo chờ người đọc).
    assert!(mo_ghi_append_an_toan(&fifo).is_err());
    let ok = d.join("ok");
    {
        let mut f = mo_ghi_append_an_toan(&ok).unwrap();
        f.write_all(b"a\n").unwrap();
    }
    assert_eq!(fs::read(&ok).unwrap(), b"a\n");
    assert!(mo_doc_an_toan(&fifo).is_ok());
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn khoa_tep_try_lock_drop_va_tran_cho() {
    let d = std::env::temp_dir().join(format!("vis-core-fsio-lock-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    let p = d.join(".lock");
    let g = khoa_tep(&p, Duration::from_secs(1)).unwrap();
    let e = khoa_tep(&p, Duration::from_millis(40)).unwrap_err();
    assert!(e.contains("VS0706") && e.contains("đang bị khoá"), "{e}");
    drop(g);
    let _g2 = khoa_tep(&p, Duration::ZERO).unwrap();
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn mo_ghi_an_toan_tao_truncate_append_va_ghi_moi_doc_quyen() {
    let d = std::env::temp_dir().join(format!("vis-core-fsio-write-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    let p = d.join("tep");
    {
        let mut f = mo_ghi_an_toan(&p, false).unwrap();
        f.write_all(b"mot").unwrap();
    }
    {
        let mut f = mo_ghi_an_toan(&p, true).unwrap();
        f.write_all(b"hai").unwrap();
    }
    assert_eq!(fs::read(&p).unwrap(), b"mothai");
    {
        let mut f = mo_ghi_an_toan(&p, false).unwrap();
        f.write_all(b"ba").unwrap();
    }
    assert_eq!(fs::read(&p).unwrap(), b"ba");
    let moi = d.join("moi");
    ghi_tep_moi_co_sync(&moi, b"x").unwrap();
    assert_eq!(fs::read(&moi).unwrap(), b"x");
    assert!(ghi_tep_moi_co_sync(&moi, b"y").is_err());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let quyen = d.join("quyen");
        ghi_tep_moi_voi_quyen(&quyen, b"q", Some(0o600)).unwrap();
        let m = fs::symlink_metadata(&quyen).unwrap();
        assert_eq!(m.permissions().mode() & 0o777, 0o600);
        let tam = tao_tep_tam_moi(&d, "x", b"abc", 0o755).unwrap();
        let mt = fs::symlink_metadata(&tam).unwrap();
        assert!(mt.is_file() && !mt.file_type().is_symlink());
        assert_eq!(mt.permissions().mode() & 0o777, 0o755);
        assert_eq!(fs::read(&tam).unwrap(), b"abc");
        // Đích symlink bị từ chối và nạn nhân nguyên vẹn.
        let nan = d.join("nan");
        fs::write(&nan, b"giu").unwrap();
        let link = d.join("link");
        std::os::unix::fs::symlink(&nan, &link).unwrap();
        assert!(ghi_tep_atomic_voi_quyen(&link, b"moi", Some(0o600), true, true).is_err());
        assert_eq!(fs::read(&nan).unwrap(), b"giu");
        assert!(fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink());
        // Quyền mới 0600 thay vì giữ quyền đích cũ.
        let tep = d.join("tep2");
        fs::write(&tep, b"cu").unwrap();
        ghi_tep_atomic_voi_quyen(&tep, b"moi", Some(0o600), true, true).unwrap();
        assert_eq!(fs::read(&tep).unwrap(), b"moi");
        assert_eq!(
            fs::symlink_metadata(&tep).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn retry_8_ten_tam_va_atomic_khong_cham_ten_trom() {
    let d = std::env::temp_dir().join(format!("vis-core-fsio-retry-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    let pid = std::process::id();
    for i in 0..8u32 {
        fs::write(d.join(format!(".x.tmp-{pid}-42-{i}")), b"giu").unwrap();
    }
    let e = tao_tep_tam_moi_voi_nano(&d, "x", b"moi", 0o600, 42).unwrap_err();
    assert_eq!(e.kind(), io::ErrorKind::AlreadyExists);
    for i in 0..8u32 {
        assert_eq!(
            fs::read(d.join(format!(".x.tmp-{pid}-42-{i}"))).unwrap(),
            b"giu"
        );
    }
    let dest = d.join("dest");
    fs::write(d.join(format!(".dest.tmp-{pid}-43-0")), b"giu0").unwrap();
    ghi_tep_atomic_voi_quyen_voi_nano(&dest, b"moi", Some(0o600), true, false, 43).unwrap();
    assert_eq!(fs::read(&dest).unwrap(), b"moi");
    assert_eq!(
        fs::read(d.join(format!(".dest.tmp-{pid}-43-0"))).unwrap(),
        b"giu0"
    );
    let dest2 = d.join("dest2");
    for i in 0..8u32 {
        fs::write(d.join(format!(".dest2.tmp-{pid}-44-{i}")), b"giu").unwrap();
    }
    let e = ghi_tep_atomic_voi_quyen_voi_nano(&dest2, b"moi", None, false, false, 44).unwrap_err();
    assert_eq!(e.kind(), io::ErrorKind::AlreadyExists);
    assert!(!dest2.exists());
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn khoa_tep_tu_choi_duong_khong_phai_tep() {
    let d = std::env::temp_dir().join(format!("vis-core-fsio-lock-dir-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    let e = khoa_tep(&d, Duration::ZERO).unwrap_err();
    assert!(e.contains("không phải tệp thường"), "{e}");
    #[cfg(all(
        unix,
        any(
            target_os = "linux",
            target_os = "android",
            target_os = "macos",
            target_os = "ios",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "dragonfly"
        )
    ))]
    {
        let that = d.join("that");
        fs::write(&that, "x").unwrap();
        let link = d.join("link.lock");
        std::os::unix::fs::symlink(&that, &link).unwrap();
        let e = khoa_tep(&link, Duration::ZERO).unwrap_err();
        assert!(e.contains("không phải tệp thường"), "symlink: {e}");
        let fifo = d.join("fifo.lock");
        assert!(std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success());
        let e = khoa_tep(&fifo, Duration::ZERO).unwrap_err();
        assert!(e.contains("không phải tệp thường"), "fifo: {e}");
    }
    let _ = fs::remove_dir_all(&d);
}
