// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-295 (VD-276 §1)** — ca **tất định** cho khe TOCTOU đường ghi (`#109b`/`#140`).
//!
//! Không dựa vào may mắn thời gian: [`chen`] là **điểm chèn chỉ test** nằm đúng khe "đã kiểm
//! quyền, chưa mở". Hook của ca hoán đổi `root/tep` thành **symlink ra ngoài** ngay tại đó.
//!
//! - **Nhánh cũ** (`ho_tro_mo_duoi_goc = false`: kiểm theo tên rồi `std::fs::write`): ghi đi theo
//!   symlink ⇒ tệp ngoài bị sửa ⇒ **ĐỎ 100/100**.
//! - **Nhánh mới** (`openat`/`openat2` + `O_NOFOLLOW`/`RESOLVE_NO_SYMLINKS`): mở gặp symlink ⇒
//!   `ELOOP`/`EXDEV`, tệp ngoài **không đổi** ⇒ **0/100**.
//!
//! Cùng một hook, cùng một thao tác `write`, chỉ khác đường mở ⇒ chứng minh bản vá đóng đúng khe.

#![cfg(all(test, unix))]

use std::cell::{Cell, RefCell};
use std::path::Path;

/// Điểm chèn **chỉ test**, đặt giữa bước kiểm quyền và bước mở/ghi thật.
pub(crate) mod chen {
    use super::*;

    type Hook = Box<dyn FnMut(&Path)>;

    thread_local! {
        static HOOK: RefCell<Option<Hook>> = const { RefCell::new(None) };
        static DEM: Cell<usize> = const { Cell::new(0) };
    }

    pub(crate) fn dat(h: Hook) {
        DEM.with(|d| d.set(0));
        HOOK.with(|c| *c.borrow_mut() = Some(h));
    }

    pub(crate) fn go() {
        HOOK.with(|c| *c.borrow_mut() = None);
        DEM.with(|d| d.set(0));
    }

    pub(crate) fn so_lan() -> usize {
        DEM.with(Cell::get)
    }

    /// No-op khi chưa đăng ký ⇒ không đổi hành vi bất kỳ ca nào khác.
    pub(crate) fn chay(p: &Path) {
        if HOOK.with(|c| c.borrow().is_none()) {
            return;
        }
        DEM.with(|d| d.set(d.get() + 1));
        if let Some(mut h) = HOOK.with(|c| c.borrow_mut().take()) {
            h(p);
            HOOK.with(|c| *c.borrow_mut() = Some(h));
        }
    }
}

use std::path::PathBuf;

use vis_core::host::FsHost;
use vis_core::host::DAU_QUYEN;

use crate::quyen::{FsGuard, Quyen, QuyenCap};

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "vis-st295-{tag}-{}-{}",
        std::process::id(),
        DEM.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("thư mục tạm");
    d
}

fn quyen_ghi(root: &Path) -> Quyen {
    Quyen {
        moc: vec![QuyenCap {
            pos: 0,
            kind: "Dir".to_string(),
            root: root.display().to_string(),
            write: true,
            allow: Vec::new(),
        }],
        bat: true,
        siet: true,
        audit: false,
        goc: root.to_path_buf(),
        allow_proc: None,
    }
}

/// Host thật: `an_toan` quyết định FsGuard dùng `openat` hay đường cũ.
struct HostThat {
    an_toan: bool,
}

impl FsHost for HostThat {
    fn ho_tro_mo_duoi_goc(&self) -> bool {
        self.an_toan
    }
    fn read(&mut self, _p: &str) -> Result<String, String> {
        Err("ca ST-295 chỉ dùng write".to_string())
    }
    fn write(&mut self, p: &str, s: &str) -> Result<(), String> {
        std::fs::write(p, s).map_err(|e| format!("không ghi được `{p}`: {e}"))
    }
    fn exists(&mut self, _p: &str) -> bool {
        false
    }
    fn list(&mut self, _p: &str) -> Result<Vec<String>, String> {
        Ok(Vec::new())
    }
}

/// Hoán đổi **nguyên tử** `root/tep` thành symlink trỏ `ngoai` (và ngược lại về tệp thật).
fn doi_sang_link(root: &Path, tep: &Path, ngoai: &Path) {
    let tam = root.join(".tam-st295");
    let _ = std::fs::remove_file(&tam);
    std::os::unix::fs::symlink(ngoai, &tam).expect("symlink tạm");
    std::fs::rename(&tam, tep).expect("rename tạm → tep");
}

fn dat_lai_tep(_root: &Path, tep: &Path) {
    let _ = std::fs::remove_file(tep);
    std::fs::write(tep, "TRONG").expect("ghi tệp trong");
}

/// Một lượt: trả `true` nếu nội dung ngoài root bị ghi đè (rò).
fn mot_luot(root: &Path, ngoai: &Path, an_toan: bool, lap: usize) -> (usize, usize) {
    let tep = root.join("tep");
    let mut ro = 0usize;
    let mut dem = 0usize;
    for _ in 0..lap {
        dat_lai_tep(root, &tep);
        std::fs::write(ngoai, "NGOAI").expect("ghi ngoài");
        let q = quyen_ghi(root);
        let mut host = HostThat { an_toan };
        let mut g = FsGuard {
            trong: &mut host,
            quyen: &q,
        };
        let r2 = root.to_path_buf();
        let t2 = tep.clone();
        let n2 = ngoai.to_path_buf();
        chen::dat(Box::new(move |_p: &Path| {
            doi_sang_link(&r2, &t2, &n2);
        }));
        let _ = g.write(tep.to_str().unwrap(), "GHI-DE");
        dem += chen::so_lan();
        chen::go();
        if std::fs::read_to_string(ngoai).unwrap_or_default() == "GHI-DE" {
            ro += 1;
        }
    }
    (ro, dem)
}

/// **Đỏ-trước**: nhánh cũ (kiểm-theo-tên → `std::fs::write`) bị hoán đổi symlink ở đúng khe ⇒
/// cả **100/100** lượt ghi ra ngoài.
#[test]
fn cu_100_tren_100_ro_ra_ngoai() {
    let d = tam("cu");
    let root = d.join("root");
    std::fs::create_dir_all(&root).expect("root");
    let ngoai = d.join("ngoai.txt");
    let (ro, dem) = mot_luot(&root, &ngoai, false, 100);
    println!("ST295-DUA cu: ro={ro}/100 dem={dem}/100 (nhanh kiem-roi-mo cu)");
    assert_eq!(dem, 100, "điểm chèn phải chạy 100 lần");
    assert_eq!(ro, 100, "nhánh cũ phải rò 100/100 (thực tế {ro})");
    let _ = std::fs::remove_dir_all(&d);
}

/// **Sau vá**: nhánh `openat`/`openat2` + `O_NOFOLLOW` gặp symlink ⇒ từ chối; **0/100** lượt rò.
#[test]
fn moi_0_tren_100_ro_ra_ngoai() {
    let d = tam("moi");
    let root = d.join("root");
    std::fs::create_dir_all(&root).expect("root");
    let ngoai = d.join("ngoai.txt");
    let (ro, dem) = mot_luot(&root, &ngoai, true, 100);
    println!("ST295-DUA moi: ro={ro}/100 dem={dem}/100 (openat/O_NOFOLLOW)");
    assert_eq!(dem, 100, "điểm chèn phải chạy 100 lần");
    assert_eq!(ro, 0, "nhánh mới không được rò (thực tế {ro})");
    let _ = std::fs::remove_dir_all(&d);
}

/// **Đối chứng**: không hoán đổi ⇒ cả hai nhánh ghi đúng tệp trong root.
#[test]
fn doi_chung_khong_hoan_doi_thi_ghi_dung_trong_root() {
    for an_toan in [false, true] {
        let d = tam("doi-chung");
        let root = d.join("root");
        std::fs::create_dir_all(&root).expect("root");
        let tep = root.join("tep");
        dat_lai_tep(&root, &tep);
        let q = quyen_ghi(&root);
        let mut host = HostThat { an_toan };
        let mut g = FsGuard {
            trong: &mut host,
            quyen: &q,
        };
        g.write(tep.to_str().unwrap(), "GHI-DE")
            .expect("ghi trong root");
        assert_eq!(std::fs::read_to_string(&tep).unwrap(), "GHI-DE");
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// **ST-300m1** — symlink thoát gốc qua `openat` phải trả **`VS0604` (`[quyền]`)** trên **mọi**
/// nền Unix. Trước vá, macOS nhận `ELOOP = 62` nhưng `loi_mo` chỉ khớp `40 | 18` (Linux) ⇒
/// lỗi thường "Too many levels of symbolic links" (đỏ-trước); nay so `rustix::io::Errno::LOOP`.
#[test]
fn symlink_thoat_goc_tra_vs0604_tren_moi_nen() {
    let d = tam("vs0604");
    let root = d.join("root");
    std::fs::create_dir_all(&root).expect("root");
    let ngoai = d.join("ngoai.txt");
    std::fs::write(&ngoai, "NGOAI").expect("ngoai");
    let tep = root.join("tep");
    std::os::unix::fs::symlink(&ngoai, &tep).expect("symlink");
    let q = quyen_ghi(&root);
    let mut host = HostThat { an_toan: true };
    let mut g = FsGuard {
        trong: &mut host,
        quyen: &q,
    };
    let e = g
        .write(tep.to_str().unwrap(), "GHI-DE")
        .expect_err("symlink thoát gốc phải bị chặn");
    assert!(e.starts_with(DAU_QUYEN), "lỗi phải mang mã VS0604: {e:?}");
    assert!(e.contains("[quyền]"), "lỗi phải có dấu [quyền]: {e:?}");
    assert_eq!(
        std::fs::read_to_string(&ngoai).unwrap(),
        "NGOAI",
        "tệp ngoài gốc không được đổi"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-309 (kiểm toán bảo mật) — đỏ trước, không cần đua.** `mo_goc` cũ dùng
/// `open(goc, O_NOFOLLOW)`: `O_NOFOLLOW` chỉ chặn **thành phần cuối**, còn các thư mục **trung
/// gian** vẫn bị đi theo symlink. Sau khi khởi động (gốc đã canonicalize), kẻ tấn công đổi một
/// thư mục cha của gốc thành symlink ⇒ lần mở sau đi ra ngoài `cap` và ghi/đọc ở đó. Ca này đổi
/// **ngay** thư mục cha (không đua) nên tất định: trước bản vá, `outside/con/tep` bị ghi.
#[test]
fn goc_bi_thay_bang_symlink_trung_gian_khong_duoc_ghi_ra_ngoai() {
    let d = tam("goc-link");
    let cha = d.join("cha");
    let root = cha.join("con");
    std::fs::create_dir_all(&root).expect("gốc cap");
    let ngoai = d.join("ngoai");
    std::fs::create_dir_all(ngoai.join("con")).expect("thư mục ngoài");
    let root_canon = std::fs::canonicalize(&root).expect("canonicalize gốc");
    let q = quyen_ghi(&root_canon);
    // Đổi thư mục cha của gốc thành symlink trỏ sang cây ngoài; tên gốc cuối vẫn là thư mục thật.
    let cha_that = d.join("cha-that");
    std::fs::rename(&cha, &cha_that).expect("đổi tên cha");
    std::os::unix::fs::symlink(&ngoai, &cha).expect("symlink cha");
    let dich = cha.join("con").join("tep");
    let mut host = HostThat { an_toan: true };
    let mut g = FsGuard {
        trong: &mut host,
        quyen: &q,
    };
    let e = g
        .write(dich.to_str().unwrap(), "RO-RA-NGOAI")
        .expect_err("gốc bị đổi qua symlink trung gian phải bị chặn");
    assert!(e.starts_with(DAU_QUYEN), "lỗi phải mang mã VS0604: {e:?}");
    assert!(
        !ngoai.join("con").join("tep").exists(),
        "không được ghi ra cây ngoài qua symlink trung gian"
    );
    let _ = std::fs::remove_dir_all(&d);
}
