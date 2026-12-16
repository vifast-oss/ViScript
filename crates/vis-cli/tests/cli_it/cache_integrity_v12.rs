// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-396a** (Sóng 85, Track v1.2) — `ADR-006 #114`: đối chiếu `source_hash` VBC1 khi nạp cache.

use std::path::{Path, PathBuf};
use std::process::Command;

fn goc() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn tim_vbc(dir: &Path) -> Vec<PathBuf> {
    let mut ds = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return ds;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            ds.extend(tim_vbc(&p));
        } else if p.extension().and_then(|x| x.to_str()) == Some("vbc") {
            ds.push(p);
        }
    }
    ds
}

fn chay(cache: &Path, f: &Path, extra: &[&str]) -> (i32, Vec<u8>) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.current_dir(goc())
        .env("VIS_CACHE_DIR", cache)
        .arg("run")
        .arg("--no-strict-caps");
    for a in extra {
        c.arg(a);
    }
    c.arg(f);
    let o = c.output().expect("chạy vis");
    (o.status.code().unwrap_or(-1), o.stdout)
}

#[test]
fn cache_trao_vbc_khac_nguon_tu_bien_dich_lai() {
    let cache = std::env::temp_dir().join(format!("vis-cacheint-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    std::fs::create_dir_all(&cache).expect("tmp");
    let dir = cache.join("work");
    std::fs::create_dir_all(&dir).expect("work");
    let a = dir.join("a.vis");
    let b = dir.join("b.vis");
    std::fs::write(&a, "fn main():\n    print(\"A\")\n").expect("ghi");
    std::fs::write(&b, "fn main():\n    print(\"B\")\n").expect("ghi");

    // populate cache
    let (c1, _) = chay(&cache, &a, &[]);
    assert_eq!(c1, 0);
    let vbc_a: Vec<PathBuf> = tim_vbc(&cache);
    assert_eq!(vbc_a.len(), 1);
    let pa = vbc_a[0].clone();
    let (c2, _) = chay(&cache, &b, &[]);
    assert_eq!(c2, 0);
    let vbc_all: Vec<PathBuf> = tim_vbc(&cache);
    assert_eq!(vbc_all.len(), 2);
    let pb = vbc_all.iter().find(|p| **p != pa).cloned().expect("b vbc");

    // overwrite a's vbc with b's bytecode
    let bytes_b = std::fs::read(&pb).expect("read b");
    std::fs::write(&pa, &bytes_b).expect("overwrite");

    // run a.vis again ⇒ must print "A", not "B"
    let (c3, out3) = chay(&cache, &a, &[]);
    assert_eq!(c3, 0);
    assert_eq!(
        String::from_utf8_lossy(&out3),
        "A\n",
        "stdout: {}",
        String::from_utf8_lossy(&out3)
    );

    let _ = std::fs::remove_dir_all(&cache);
}

#[test]
fn cache_trao_vbc_cung_main_khac_phu_thuoc_bi_tu_choi() {
    let cache = std::env::temp_dir().join(format!("vis-cacheint-dep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    std::fs::create_dir_all(cache.join("work")).expect("tmp");
    let dir = cache.join("work");
    let main = dir.join("main.vis");
    let dep = dir.join("x.vis");
    std::fs::write(
        &main,
        "use ./x
fn main():\n    print(x.gia())\n",
    )
    .expect("ghi main");
    std::fs::write(&dep, "pub fn gia() -> int:\n    1\n").expect("ghi dep 1");
    let (c1, o1) = chay(&cache, &main, &[]);
    assert_eq!(c1, 0, "{}", String::from_utf8_lossy(&o1));
    assert_eq!(String::from_utf8_lossy(&o1), "1\n");
    let vbc1 = tim_vbc(&cache);
    assert_eq!(vbc1.len(), 1);
    let p1 = vbc1[0].clone();
    std::fs::write(&dep, "pub fn gia() -> int:\n    2\n").expect("ghi dep 2");
    let (c2, o2) = chay(&cache, &main, &[]);
    assert_eq!(c2, 0, "{}", String::from_utf8_lossy(&o2));
    assert_eq!(String::from_utf8_lossy(&o2), "2\n");
    let vbc2 = tim_vbc(&cache);
    assert_eq!(vbc2.len(), 2);
    let p2 = vbc2.iter().find(|p| **p != p1).cloned().expect("p2");
    let bytes2 = std::fs::read(&p2).expect("doc p2");
    std::fs::write(&p1, &bytes2).expect("trao artifact");
    std::fs::write(&dep, "pub fn gia() -> int:\n    1\n").expect("tro dep 1");
    let (c3, o3) = chay(&cache, &main, &[]);
    assert_eq!(c3, 0, "{}", String::from_utf8_lossy(&o3));
    assert_eq!(
        String::from_utf8_lossy(&o3),
        "1\n",
        "artifact trao tu slot khac phu thuoc phai bi tu choi"
    );
    let _ = std::fs::remove_dir_all(&cache);
}

#[test]
fn cache_nguon_hop_le_van_hit_sach() {
    let cache = std::env::temp_dir().join(format!("vis-cacheint2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    std::fs::create_dir_all(&cache).expect("tmp");
    let dir = cache.join("work");
    std::fs::create_dir_all(&dir).expect("work");
    let a = dir.join("a.vis");
    std::fs::write(&a, "fn main():\n    print(\"A\")\n").expect("ghi");

    let (c1, o1) = chay(&cache, &a, &[]);
    assert_eq!(c1, 0);
    assert_eq!(String::from_utf8_lossy(&o1), "A\n");
    let n1 = tim_vbc(&cache).len();
    assert_eq!(n1, 1);

    let (c2, o2) = chay(&cache, &a, &[]);
    assert_eq!(c2, 0);
    assert_eq!(String::from_utf8_lossy(&o2), "A\n");
    let n2 = tim_vbc(&cache).len();
    assert_eq!(n2, 1);

    let _ = std::fs::remove_dir_all(&cache);
}

/// **ST-514 lát 1 (VD-597)**: chương trình sai kiểu qua `dyn` bị frontend chối
/// `VS0412` ở **mọi** lượt chạy với cache đã bật — khoá giả định "frontend chạy
/// trước khi tra cache" (lát trait_methods thuần tyck, không bump PHIEN_BAN):
/// lượt đầu không sinh `.vbc`, lượt sau vẫn chối chứ không chạy từ cache.
#[test]
fn cache_sai_kieu_qua_dyn_van_choi_o_luot_sau() {
    let cache = std::env::temp_dir().join(format!("vis-cacheint3-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    std::fs::create_dir_all(&cache).expect("tmp");
    let dir = cache.join("work");
    std::fs::create_dir_all(&dir).expect("work");
    let a = dir.join("a.vis");
    std::fs::write(
        &a,
        "trait F:\n    fn lay(self, x: int) -> int\ntype HocSinh:\n    ten: str\nimpl F for HocSinh:\n    fn lay(self, x: int) -> int:\n        x\nfn qua(v: dyn F, s: str) -> int:\n    v.lay(s)\nfn main():\n    let h: HocSinh = HocSinh(ten: \"An\")\n    print(qua(h, \"x\"))\n",
    )
    .expect("ghi");

    for lan in 1..=2 {
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .current_dir(goc())
            .env("VIS_CACHE_DIR", &cache)
            .args(["run", "--no-strict-caps"])
            .arg(&a)
            .output()
            .expect("chạy vis");
        let err =
            String::from_utf8_lossy(&o.stderr).to_string() + &String::from_utf8_lossy(&o.stdout);
        assert_eq!(
            o.status.code().unwrap_or(-1),
            2,
            "lượt {lan}: phải chối tĩnh exit 2, got: {err}"
        );
        assert!(err.contains("VS0412"), "lượt {lan}: cần VS0412, got: {err}");
    }
    assert!(
        tim_vbc(&cache).is_empty(),
        "chương trình bị chối ở frontend không được sinh bytecode cache"
    );
    let _ = std::fs::remove_dir_all(&cache);
}

fn tao_symlink_tep(link: &Path, target: &Path) -> bool {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link).is_ok()
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_file(target, link).is_ok()
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (link, target);
        false
    }
}

fn tao_symlink_thu_muc(link: &Path, target: &Path) -> bool {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link).is_ok()
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_dir(target, link).is_ok()
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (link, target);
        false
    }
}

fn xoa_link(p: &Path) {
    let _ = std::fs::remove_file(p);
    let _ = std::fs::remove_dir(p);
}

fn chay_cache(cache: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(goc())
        .env("VIS_CACHE_DIR", cache)
        .arg("cache")
        .args(args)
        .output()
        .expect("chạy vis cache");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn setup_a(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
    let cache = std::env::temp_dir().join(format!("vis-cacheint-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    std::fs::create_dir_all(cache.join("work")).expect("tmp");
    let a = cache.join("work/a.vis");
    std::fs::write(&a, "fn main():\n    print(\"A\")\n").expect("ghi");
    let work = cache.join("work");
    (cache, a, work)
}

#[test]
fn cache_symlink_tmp_cu_khong_ghi_de_nan_nhan() {
    // Link trồng ở tên tmp cũ `<hash>.vbc.tmp`; code hiện tại không bao giờ dùng tên này
    // (tmp là `.{ten}.tmp-{pid}-{nano}-{thu}` với `create_new`) — ca này khoá hồi quy mẫu
    // tên cũ, phòng thủ hiện tại nằm ở `create_new` (không test race trực tiếp được).
    let (cache, a, _) = setup_a("symtmp");
    let (c1, _) = chay(&cache, &a, &[]);
    assert_eq!(c1, 0);
    let vbc = tim_vbc(&cache);
    assert_eq!(vbc.len(), 1);
    let pa = vbc[0].clone();
    let victim = cache.join("victim.txt");
    std::fs::write(&victim, b"MARKER").unwrap();
    std::fs::remove_file(&pa).unwrap();
    let tmp_cu = pa.with_extension("vbc.tmp");
    let co_link = tao_symlink_tep(&tmp_cu, &victim);
    let (c2, out2) = chay(&cache, &a, &[]);
    assert_eq!(c2, 0);
    assert_eq!(String::from_utf8_lossy(&out2), "A\n");
    assert_eq!(std::fs::read(&victim).unwrap(), b"MARKER");
    if co_link {
        let vbc = tim_vbc(&cache);
        assert_eq!(vbc.len(), 1);
        let m = std::fs::symlink_metadata(&vbc[0]).unwrap();
        assert!(m.file_type().is_file() && !m.file_type().is_symlink());
    }
    let _ = std::fs::remove_dir_all(&cache);
}

#[test]
fn cache_symlink_dich_khong_bi_ghi_de_va_van_dung_nguon() {
    let (cache, a, work) = setup_a("symdst");
    let (c1, _) = chay(&cache, &a, &[]);
    assert_eq!(c1, 0);
    let vbc = tim_vbc(&cache);
    assert_eq!(vbc.len(), 1);
    let pa = vbc[0].clone();
    let victim = work.join("victim.bin");
    std::fs::write(&victim, b"VICTIM").unwrap();
    std::fs::remove_file(&pa).unwrap();
    let co_link = tao_symlink_tep(&pa, &victim);
    let (c2, out2) = chay(&cache, &a, &[]);
    assert_eq!(c2, 0);
    assert_eq!(String::from_utf8_lossy(&out2), "A\n");
    assert_eq!(std::fs::read(&victim).unwrap(), b"VICTIM");
    if co_link {
        assert!(
            std::fs::symlink_metadata(&pa)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false),
            "đích symlink không được ghi đè"
        );
    }
    // dangling symlink cũng bị từ chối, vẫn biên dịch chạy đúng.
    std::fs::remove_file(&pa).ok();
    let khong_co = work.join("khong-ton-tai");
    let co_dangling = tao_symlink_tep(&pa, &khong_co);
    let (c3, out3) = chay(&cache, &a, &[]);
    assert_eq!(c3, 0);
    assert_eq!(String::from_utf8_lossy(&out3), "A\n");
    if co_dangling {
        assert!(
            std::fs::symlink_metadata(&pa)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false),
            "dangling symlink phải còn nguyên"
        );
    }
    let _ = std::fs::remove_dir_all(&cache);
}

#[test]
fn cache_symlink_thu_muc_bi_tu_choi() {
    let (cache, _a, _) = setup_a("symdir");
    let real = cache.with_file_name(format!("vis-cacheint-real-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&real);
    std::fs::create_dir_all(&real).unwrap();
    let link = cache.clone();
    let _ = std::fs::remove_dir_all(&cache);
    let co_link = tao_symlink_thu_muc(&link, &real);
    let work = real.with_file_name(format!("vis-cacheint-work-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    let f = work.join("a.vis");
    std::fs::write(&f, "fn main():\n    print(\"A\")\n").unwrap();
    let (c, out) = chay(&cache, &f, &[]);
    assert_eq!(c, 0);
    assert_eq!(String::from_utf8_lossy(&out), "A\n");
    if co_link {
        assert!(
            tim_vbc(&real).is_empty(),
            "không được ghi cache qua symlink"
        );
        xoa_link(&link);
    }
    let _ = std::fs::remove_dir_all(&real);
    let _ = std::fs::remove_dir_all(&work);
    let _ = std::fs::remove_dir_all(&cache);
}

#[test]
fn cache_qua_tran_bi_bo_qua_va_ghi_lai_hop_le() {
    let (cache, a, _) = setup_a("big");
    let (c1, _) = chay(&cache, &a, &[]);
    assert_eq!(c1, 0);
    let pa = tim_vbc(&cache)[0].clone();
    let f = std::fs::OpenOptions::new().write(true).open(&pa).unwrap();
    f.set_len(64 * 1024 * 1024 + 1).unwrap();
    drop(f);
    let (c2, out2) = chay(&cache, &a, &[]);
    assert_eq!(c2, 0);
    assert_eq!(String::from_utf8_lossy(&out2), "A\n");
    let m = std::fs::symlink_metadata(&pa).unwrap();
    assert!(m.file_type().is_file());
    assert!(m.len() <= 64 * 1024 * 1024);
    let _ = std::fs::remove_dir_all(&cache);
}

#[cfg(unix)]
#[test]
fn cache_mode_0700_va_0600() {
    use std::os::unix::fs::PermissionsExt;
    let (cache, a, _) = setup_a("mode");
    let (c, _) = chay(&cache, &a, &[]);
    assert_eq!(c, 0);
    let dm = std::fs::metadata(&cache).unwrap().permissions().mode() & 0o777;
    assert_eq!(dm, 0o700, "mode thư mục cache: {dm:o}");
    let pa = tim_vbc(&cache)[0].clone();
    let fm = std::fs::metadata(&pa).unwrap().permissions().mode() & 0o777;
    assert_eq!(fm, 0o600, "mode tệp cache: {fm:o}");
    let _ = std::fs::remove_dir_all(&cache);
}

#[cfg(unix)]
#[test]
fn cache_thu_muc_0777_co_san_bi_tu_choi_va_siet_lai_0700() {
    use std::os::unix::fs::PermissionsExt;
    let (cache, a, work) = setup_a("mode777");
    let (c1, o1) = chay(&cache, &a, &[]);
    assert_eq!(c1, 0);
    assert_eq!(String::from_utf8_lossy(&o1), "A\n");
    let pa = tim_vbc(&cache)[0].clone();
    // Tráo artifact bằng nội dung lạ (hợp lệ về byte nhưng sai slot) rồi nới quyền thư mục.
    let other = work.join("other.vis");
    std::fs::write(&other, "fn main():\n    print(\"B\")\n").unwrap();
    let (c2, _) = chay(&cache, &other, &[]);
    assert_eq!(c2, 0);
    let pb = tim_vbc(&cache).into_iter().find(|p| *p != pa).expect("pb");
    let bytes_b = std::fs::read(&pb).unwrap();
    std::fs::write(&pa, &bytes_b).unwrap();
    std::fs::set_permissions(&cache, std::fs::Permissions::from_mode(0o777)).unwrap();
    // Đường đọc phải từ chối thư mục 0777 ⇒ rebuild từ nguồn ⇒ in A và siết lại 0700.
    let (c3, o3) = chay(&cache, &a, &[]);
    assert_eq!(c3, 0);
    assert_eq!(String::from_utf8_lossy(&o3), "A\n");
    let dm = std::fs::metadata(&cache).unwrap().permissions().mode() & 0o777;
    assert_eq!(dm, 0o700, "phải siết lại 0700 sau rebuild: {dm:o}");
    let _ = std::fs::remove_dir_all(&cache);
}

#[test]
fn cache_clear_don_tmp_moi_va_khong_di_theo_symlink_dir() {
    let cache = std::env::temp_dir().join(format!("vis-cacheint-clear-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(cache.join("a.vbc"), b"x").unwrap();
    std::fs::write(cache.join("a.vbc.tmp"), b"x").unwrap();
    std::fs::write(cache.join(".a.vbc.tmp-999-1-0"), b"x").unwrap();
    std::fs::write(cache.join("note.txt"), b"x").unwrap();
    std::fs::write(cache.join("foo.tmp.txt"), b"x").unwrap();
    std::fs::write(cache.join("notes.tmp"), b"x").unwrap();
    let victim = cache.with_file_name(format!("vis-cacheint-victim-{}", std::process::id()));
    std::fs::write(&victim, b"VICTIM").unwrap();
    let link_tmp = cache.join(".a.vbc.tmp-1-2-3");
    let co_link = tao_symlink_tep(&link_tmp, &victim);
    let (c, _o, e) = chay_cache(&cache, &["--clear"]);
    assert_eq!(c, 0);
    assert!(e.contains("đã xoá"), "{e}");
    assert!(!cache.join("a.vbc").exists());
    assert!(!cache.join("a.vbc.tmp").exists());
    assert!(!cache.join(".a.vbc.tmp-999-1-0").exists());
    if co_link {
        assert!(!link_tmp.exists());
        assert_eq!(std::fs::read(&victim).unwrap(), b"VICTIM");
    }
    assert!(cache.join("note.txt").is_file());
    assert!(cache.join("foo.tmp.txt").is_file());
    assert!(cache.join("notes.tmp").is_file());
    let _ = std::fs::remove_file(&victim);
    let _ = std::fs::remove_dir_all(&cache);

    let real = std::env::temp_dir().join(format!("vis-cacheint-clearreal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&real);
    std::fs::create_dir_all(&real).unwrap();
    std::fs::write(real.join("x.vbc"), b"x").unwrap();
    let link = std::env::temp_dir().join(format!("vis-cacheint-clearlink-{}", std::process::id()));
    xoa_link(&link);
    if tao_symlink_thu_muc(&link, &real) {
        let (c2, _o2, e2) = chay_cache(&link, &["--clear"]);
        assert_eq!(c2, 0);
        assert!(e2.contains("0 tệp"), "{e2}");
        assert!(real.join("x.vbc").is_file());
        xoa_link(&link);
    }
    let _ = std::fs::remove_dir_all(&real);
}

#[test]
fn cache_dich_khong_phai_file_thuong_van_chay_tu_nguon() {
    // (1) đích .vbc là thư mục ⇒ từ chối ghi cache, vẫn chạy đúng từ nguồn.
    let (cache, a, _) = setup_a("dsttype");
    let (c1, _) = chay(&cache, &a, &[]);
    assert_eq!(c1, 0);
    let pa = tim_vbc(&cache)[0].clone();
    std::fs::remove_file(&pa).unwrap();
    std::fs::create_dir(&pa).unwrap();
    let (c2, out2) = chay(&cache, &a, &[]);
    assert_eq!(c2, 0);
    assert_eq!(String::from_utf8_lossy(&out2), "A\n");
    assert!(pa.is_dir(), "thư mục đích phải còn nguyên");
    let _ = std::fs::remove_dir_all(&cache);

    // (2) VIS_CACHE_DIR trỏ vào tệp thường ⇒ fail-soft, chạy từ nguồn.
    let pid = std::process::id();
    let cache2 = std::env::temp_dir().join(format!("vis-cacheint-cachefile-{pid}"));
    let _ = std::fs::remove_file(&cache2);
    let _ = std::fs::remove_dir_all(&cache2);
    std::fs::write(&cache2, b"not a dir").unwrap();
    let src = std::env::temp_dir().join(format!("vis-cacheint-srcfile-{pid}.vis"));
    std::fs::write(&src, "fn main():\n    print(\"A\")\n").unwrap();
    let (c3, out3) = chay(&cache2, &src, &[]);
    assert_eq!(c3, 0);
    assert_eq!(String::from_utf8_lossy(&out3), "A\n");
    assert_eq!(std::fs::read(&cache2).unwrap(), b"not a dir");
    let _ = std::fs::remove_file(&cache2);
    let _ = std::fs::remove_file(&src);

    // (3) đích .vbc là FIFO (Unix) ⇒ từ chối ghi, FIFO còn nguyên.
    #[cfg(unix)]
    {
        let (cache3, a3, _) = setup_a("dstfifo");
        let (c4, _) = chay(&cache3, &a3, &[]);
        assert_eq!(c4, 0);
        let p3 = tim_vbc(&cache3)[0].clone();
        std::fs::remove_file(&p3).unwrap();
        let st = Command::new("mkfifo").arg(&p3).status().expect("mkfifo");
        assert!(st.success(), "mkfifo thất bại");
        let (c5, out5) = chay(&cache3, &a3, &[]);
        assert_eq!(c5, 0);
        assert_eq!(String::from_utf8_lossy(&out5), "A\n");
        use std::os::unix::fs::FileTypeExt;
        let m = std::fs::symlink_metadata(&p3).unwrap();
        assert!(m.file_type().is_fifo(), "FIFO phải còn nguyên");
        let _ = std::fs::remove_dir_all(&cache3);
    }
}

#[test]
fn cache_khong_xac_dinh_duoc_thu_muc_exit_khac_0() {
    for co in [&["--path"][..], &["--clear"][..], &[][..]] {
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .current_dir(goc())
            .env_remove("VIS_CACHE_DIR")
            .env_remove("XDG_CACHE_HOME")
            .env_remove("HOME")
            .env_remove("USERPROFILE")
            .arg("cache")
            .args(co)
            .output()
            .expect("chạy vis cache");
        let c = o.status.code().unwrap_or(-1);
        let e = String::from_utf8_lossy(&o.stderr);
        assert_eq!(c, 2, "{co:?}: {e}");
        assert!(e.contains("không xác định được thư mục cache"), "{e}");
        assert!(
            o.stdout.is_empty(),
            "{co:?}: {:?}",
            String::from_utf8_lossy(&o.stdout)
        );
    }
}

#[test]
fn cache_tu_choi_doi_so_thua_khong_xoa() {
    let cache = std::env::temp_dir().join(format!("vis-cacheint-extra-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&cache);
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(cache.join("giu.vbc"), b"x").unwrap();
    for args in [
        &["--path", "extra"][..],
        &["--clear", "extra"][..],
        &["--path", "--clear"][..],
        &[][..],
    ] {
        let extra_arg = args.len() > 1;
        if !extra_arg {
            continue;
        }
        let (c, o, e) = chay_cache(&cache, args);
        assert_eq!(c, 2, "{args:?}: out={o:?} err={e:?}");
        assert!(o.is_empty(), "{args:?}: {o:?}");
        assert!(e.contains("cờ lạ"), "{args:?}: {e}");
        assert!(cache.join("giu.vbc").is_file(), "{args:?}: không được xoá");
    }
    // `vis cache` với đối số đầu là cờ lạ vẫn báo lỗi như cũ.
    let (c2, _o2, e2) = chay_cache(&cache, &["--la"]);
    assert_eq!(c2, 2);
    assert!(e2.contains("cờ lạ"), "{e2}");
    let _ = std::fs::remove_dir_all(&cache);
}
