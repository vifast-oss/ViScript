// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880 (ADR-026 §2.5)** — `vis pkg gc --root` nhiều dự án dùng chung Global Store:
//! hợp tham chiếu mọi lock, giữ gói chia sẻ, không theo symlink, từ chối khi không có lock.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-gc-multi-{tag}-{}-{}", std::process::id(), n));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    std::fs::write(d.join(".vis_home_root"), "").expect("marker");
    d
}

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test/pkg/registry")
}

fn vis_home(cwd: &Path) -> PathBuf {
    let c = std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.to_path_buf());
    for a in c.ancestors() {
        if a.join(".vis_home_root").is_file() {
            return a.join(".vis-home");
        }
    }
    c.join(".vis-home")
}

fn vis(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .env("VIS_HOME", vis_home(cwd))
        .args(args)
        .output()
        .expect("chạy vis");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).to_string(),
        String::from_utf8_lossy(&o.stderr).to_string(),
    )
}

fn ghi(p: &Path, s: &str) {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).expect("mkdir");
    }
    std::fs::write(p, s).expect("ghi");
}

fn du_an(d: &Path) {
    ghi(
        &d.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(&d.join("src/main.vis"), "fn main():\n    pass\n");
}

fn them_util(ws: &Path) {
    du_an(ws);
    let fx = fixture();
    let (c, _o, e) = vis(ws, &["add", "util", "--registry", fx.to_str().unwrap()]);
    assert_eq!(c, 0, "add util tại {}: {e}", ws.display());
}

#[test]
fn gc_nhieu_root_giu_goi_chia_se_va_don_mo_coi() {
    let root = tmp_dir("root");
    let a = root.join("a");
    let b = root.join("b");
    them_util(&a);
    them_util(&b);
    let store = vis_home(&root).join("store/pkg");
    let util: Vec<PathBuf> = std::fs::read_dir(&store)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    assert_eq!(
        util.len(),
        1,
        "hai dự án chia sẻ đúng 1 thư mục kho: {util:?}"
    );
    std::fs::create_dir_all(store.join("mo-coi@0.1.0-0000000000000000")).unwrap();
    let lock_a = std::fs::read_to_string(a.join("vis.lock")).unwrap();
    let lock_b = std::fs::read_to_string(b.join("vis.lock")).unwrap();
    let (c, o, e) = vis(
        &root,
        &["pkg", "gc", "--root", "a", "--root", "b", "--dry-run"],
    );
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("sẽ xoá mo-coi@"), "{o}");
    assert!(store.join("mo-coi@0.1.0-0000000000000000").is_dir());
    let (c, o, e) = vis(&root, &["pkg", "gc", "--root", "a", "--root", "b"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("đã xoá mo-coi@"), "{o}");
    assert!(!store.join("mo-coi@0.1.0-0000000000000000").exists());
    assert!(util[0].is_dir(), "gói chia sẻ phải còn");
    assert_eq!(std::fs::read_to_string(a.join("vis.lock")).unwrap(), lock_a);
    assert_eq!(std::fs::read_to_string(b.join("vis.lock")).unwrap(), lock_b);
    let (c, o, e) = vis(&root, &["pkg", "gc", "--root", "a", "--root", "b"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("0 gói"), "{o}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn gc_lap_root_long_nhau_va_khong_tao_vis() {
    let root = tmp_dir("lap");
    let a = root.join("a");
    them_util(&a);
    let store = vis_home(&root).join("store/pkg");
    std::fs::create_dir_all(store.join("rac@0.1.0-0000000000000000")).unwrap();
    let (c, o, e) = vis(
        &root,
        &["pkg", "gc", "--root", ".", "--root", "a", "--root", "a"],
    );
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("đã xoá rac@"), "{o}");
    assert!(!store.join("rac@0.1.0-0000000000000000").exists());
    assert!(!a.join(".vis").exists(), "không tạo .vis trong dự án");
    assert!(!root.join(".vis").exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn gc_nhieu_root_tu_choi_khi_khong_root_nao_co_lock() {
    let root = tmp_dir("khong-lock");
    let a = root.join("a");
    std::fs::create_dir_all(&a).unwrap();
    let store = vis_home(&root).join("store/pkg");
    std::fs::create_dir_all(store.join("giu@0.1.0-0000000000000000")).unwrap();
    let (c, _o, e) = vis(&root, &["pkg", "gc", "--root", "a", "--root", "."]);
    assert_eq!(c, 2, "{e}");
    assert!(e.contains("vis.lock"), "{e}");
    assert!(store.join("giu@0.1.0-0000000000000000").is_dir());
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn gc_khong_theo_symlink_va_khong_xoa_ngoai_store() {
    let root = tmp_dir("symlink");
    let a = root.join("a");
    them_util(&a);
    let store = vis_home(&root).join("store/pkg");
    let ngoai = root.join("ngoai");
    std::fs::create_dir_all(&ngoai).unwrap();
    std::fs::write(ngoai.join("giu.txt"), "khong-xoa").unwrap();
    let link = store.join("link@0.1.0-0000000000000000");
    std::os::unix::fs::symlink(&ngoai, &link).unwrap();
    let (c, _o, e) = vis(&root, &["pkg", "gc", "--root", "a"]);
    assert_eq!(c, 0, "{e}");
    assert!(!link
        .symlink_metadata()
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false));
    assert!(
        ngoai.join("giu.txt").is_file(),
        "không được xoá nội dung ngoài store"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn gc_mot_root_giu_goi_cua_du_an_da_biet_va_giu_tmp_dang_song() {
    let root = tmp_dir("known");
    let a = root.join("a");
    let b = root.join("b");
    them_util(&a);
    them_util(&b);
    let store = vis_home(&root).join("store/pkg");
    let util: Vec<PathBuf> = std::fs::read_dir(&store)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && !p
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("mo-coi")
        })
        .collect();
    assert!(!util.is_empty(), "phải có gói util trong kho");
    let tmp = vis_home(&root).join("store/tmp");
    std::fs::create_dir_all(&tmp).unwrap();
    let song = tmp.join(format!("{}-999-1", std::process::id()));
    let rac = tmp.join("rac-tmp");
    std::fs::create_dir_all(&song).unwrap();
    std::fs::create_dir_all(&rac).unwrap();
    std::fs::create_dir_all(store.join("mo-coi@0.1.0-0000000000000000")).unwrap();
    // Chỉ truyền --root a: b vẫn được bảo vệ nhờ known-roots đã ghi lúc add.
    let (c, o, e) = vis(&root, &["pkg", "gc", "--root", "a"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("đã xoá mo-coi@"), "{o}");
    for u in &util {
        assert!(u.is_dir(), "gói của dự án khác phải còn: {}", u.display());
    }
    assert!(song.is_dir(), "tmp của tiến trình còn sống phải được giữ");
    assert!(!rac.exists(), "tmp mồ côi/không đúng dạng phải bị dọn");
    let _ = std::fs::remove_dir_all(&root);
}

fn chmod_w_tat_ca(p: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755));
        if p.is_dir() {
            if let Ok(rd) = std::fs::read_dir(p) {
                for e in rd.flatten() {
                    chmod_w_tat_ca(&e.path());
                }
            }
        }
    }
    #[cfg(not(unix))]
    let _ = p;
}

#[cfg(unix)]
#[test]
fn st890_gc_giu_goi_moi_co_marker_va_don_khi_da_cu() {
    let root = tmp_dir("grace");
    let a = root.join("a");
    them_util(&a);
    let store = vis_home(&root).join("store/pkg");
    let moi = store.join("moi@0.1.0-0000000000000000");
    std::fs::create_dir_all(&moi).unwrap();
    std::fs::write(
        moi.join(".vis-tree.sha256"),
        format!("{}\n", "a".repeat(64)),
    )
    .unwrap();
    let (c, o, e) = vis(&a, &["pkg", "gc", "--root", "a", "--dry-run"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("giữ moi@") && !o.contains("sẽ xoá moi@"), "{o}");
    let (c, o, e) = vis(&a, &["pkg", "gc", "--root", "a"]);
    assert_eq!(c, 0, "{e}");
    assert!(moi.is_dir(), "gói mới có marker phải được giữ");
    assert!(!o.contains("đã xoá moi@"), "{o}");
    let f = std::fs::File::open(&moi).unwrap();
    let cu = std::time::SystemTime::now() - std::time::Duration::from_secs(120);
    f.set_modified(cu).unwrap();
    drop(f);
    let (c, o, e) = vis(&a, &["pkg", "gc", "--root", "a"]);
    assert_eq!(c, 0, "{e}");
    assert!(o.contains("đã xoá moi@"), "{o}");
    assert!(!moi.exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn st896_lock_hong_bao_loi_ro_va_khong_xoa_gi() {
    let root = tmp_dir("lock-hong");
    let a = root.join("a");
    them_util(&a);
    let store = vis_home(&root).join("store/pkg");
    let mo_coi = store.join("mo-coi@0.1.0-0000000000000000");
    std::fs::create_dir_all(&mo_coi).unwrap();
    ghi(&a.join("vis.lock"), "dang_hong = [\n");
    let (c, _o, e) = vis(&a, &["pkg", "gc", "--root", "a"]);
    assert_eq!(c, 2, "{e}");
    assert!(
        e.contains("vis.lock") && e.contains("hỏng") && e.contains("từ chối dọn"),
        "{e}"
    );
    assert!(mo_coi.is_dir(), "gc lỗi phải không xoá gì");
    assert!(
        std::fs::read_dir(&store)
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("util@")),
        "gói đang dùng phải còn"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn st896_known_roots_duong_dan_xuong_dong_duoc_ma_hoa_hex() {
    let root = tmp_dir("known-hex");
    let x = root.join("du\nan");
    them_util(&x);
    let known = std::fs::read_to_string(vis_home(&root).join("store/known-roots")).unwrap();
    assert!(
        known.contains("hex:"),
        "phải mã hoá path có newline: {known:?}"
    );
    let c = root.join("c");
    du_an(&c);
    let fx = fixture();
    let (code, _o, e) = vis(&c, &["add", "http", "--registry", fx.to_str().unwrap()]);
    assert_eq!(code, 0, "add http: {e}");
    let store = vis_home(&root).join("store/pkg");
    let (code, o, e) = vis(&c, &["pkg", "gc", "--root", "c"]);
    assert_eq!(code, 0, "{o}{e}");
    assert!(
        std::fs::read_dir(&store)
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().starts_with("util@")),
        "known-root mã hoá hex phải được giải để giữ gói util: {o}{e}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[test]
fn st898_gc_khong_mien_vo_han_khi_mtime_tuong_lai() {
    let root = tmp_dir("tuong-lai");
    let a = root.join("a");
    them_util(&a);
    let store = vis_home(&root).join("store/pkg");
    let dir = store.join("tuong-lai@0.1.0-0000000000000000");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join(".vis-tree.sha256"),
        format!("{}\n", "a".repeat(64)),
    )
    .unwrap();
    let f = std::fs::File::open(&dir).unwrap();
    f.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(10 * 365 * 86400))
        .unwrap();
    drop(f);
    let (c, o, e) = vis(&a, &["pkg", "gc", "--root", "a", "--dry-run"]);
    assert_eq!(c, 0, "{e}");
    assert!(
        o.contains("sẽ xoá tuong-lai@"),
        "mtime tương lai xa phải bị dọn: {o}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn store_dich_hong_tu_lanh_khi_sync() {
    let root = tmp_dir("selfheal");
    let a = root.join("a");
    them_util(&a);
    let store = vis_home(&root).join("store/pkg");
    let util = std::fs::read_dir(&store)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .find(|p| p.is_dir())
        .expect("có gói util");
    chmod_w_tat_ca(&util);
    std::fs::remove_dir_all(&util).expect("xoá gói hợp lệ để dựng đích hỏng");
    std::fs::create_dir_all(&util).expect("đích rỗng hỏng");
    let (c, _o, e) = vis(&a, &["sync"]);
    assert_eq!(c, 0, "sync phải tự lành đích hỏng: {e}");
    assert!(
        util.join(".vis-tree.sha256").is_file(),
        "đích phải được ghi lại đủ marker"
    );
    let (c, o, e) = vis(&a, &["pkg", "verify"]);
    assert_eq!(c, 0, "verify sau tự lành: {e}");
    assert!(o.contains("OK"), "{o}");
    let _ = std::fs::remove_dir_all(&root);
}

/// **ST-1178** (VD-927 #4) — khoá store `$VIS_HOME/store/.lock` của tiến trình khác chặn
/// `vis pkg gc` có trần (không xoá gói khi chưa có lock); nhả lock ⇒ gc chạy tiếp; file lock
/// cố định không bị dọn. Đồng thời `vis sync` hai tiến trình song song vẫn lành mạnh.
#[test]
fn st1178_khoa_store_chan_gc_va_sync_hai_tien_trinh() {
    let root = tmp_dir("store-lock");
    let a = root.join("a");
    them_util(&a);
    let home = vis_home(&root);
    let lock_p = home.join("store/.lock");
    assert!(
        lock_p.is_file(),
        "store lock phải tồn tại sau add: {lock_p:?}"
    );

    // Giữ lock store bằng tiến trình con `flock` (cùng cơ chế File::lock trên Linux; fallback skip
    // nếu thiếu `flock`).
    let co_flock = Command::new("/bin/sh")
        .args(["-c", "command -v flock >/dev/null 2>&1"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if co_flock {
        let mut giu = Command::new("flock")
            .arg(lock_p.to_str().unwrap())
            .args(["-c", "sleep 1.2"])
            .spawn()
            .expect("spawn flock");
        std::thread::sleep(std::time::Duration::from_millis(120));
        // gc chạy trong lúc lock bị giữ: phải chờ có trần rồi thành công sau khi nhả (1.2s < 30s).
        let (c, _o, e) = vis(&root, &["pkg", "gc", "--root", "a", "--dry-run"]);
        assert_eq!(c, 0, "gc phải chờ lock rồi chạy tiếp: {e}");
        let _ = giu.wait();
        assert!(
            lock_p.is_file(),
            "tệp lock không được xoá khi gc/publish xong"
        );
    }

    // Hai sync song song cùng dự án: tuần tự hoá bằng store lock, cả hai exit 0, lock hợp lệ.
    let b = root.join("b");
    du_an(&b);
    ghi(
        &b.join("vis.toml"),
        "[package]\nname = \"b\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n[dependencies]\nutil = \"=0.1.0\"\n",
    );
    let children: Vec<std::process::Child> = (0..2)
        .map(|_| {
            Command::new(env!("CARGO_BIN_EXE_vis"))
                .current_dir(&b)
                .env("VIS_HOME", &home)
                .args(["sync", "--registry", fixture().to_str().unwrap()])
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .expect("spawn sync")
        })
        .collect();
    let mut out_ok = true;
    for ch in children {
        let o = ch.wait_with_output().expect("wait sync");
        if !o.status.success() {
            out_ok = false;
            eprintln!(
                "sync lỗi: {}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            );
        }
    }
    assert!(out_ok, "hai sync song song phải cùng thành công");
    let (c, o, e) = vis(&b, &["pkg", "verify"]);
    assert_eq!(c, 0, "verify sau sync: {o}{e}");
    assert!(lock_p.is_file(), "store/.lock vẫn còn sau sync");
}
