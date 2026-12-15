// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-949** — vendor staging nguyên tử, publish dọn tmp mồ côi.

use std::path::{Path, PathBuf};
use std::process::Command;

fn tmp_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let n = DEM.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("vis-st949-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn vis_home(cwd: &Path, home: &Path, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(cwd)
        .env("VIS_HOME", home)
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

fn doc(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("đọc {}: {e}", p.display()))
}

#[cfg(unix)]
fn snap_cay(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn di(p: &Path, root: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        let Ok(rd) = std::fs::read_dir(p) else { return };
        let mut ds: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        ds.sort();
        for x in ds {
            if x.is_dir() {
                di(&x, root, out);
            } else if let Ok(b) = std::fs::read(&x) {
                let rel = x
                    .strip_prefix(root)
                    .unwrap_or(&x)
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, b));
            }
        }
    }
    let mut out = Vec::new();
    di(root, root, &mut out);
    out
}

struct Fixture {
    d: PathBuf,
    home: PathBuf,
    pkg: PathBuf,
    app: PathBuf,
    reg: PathBuf,
}

fn fixture(tag: &str) -> Fixture {
    let d = tmp_dir(tag);
    let home = d.join(".vis-home");
    let pkg = d.join("pkg");
    ghi(
        &pkg.join("vis.toml"),
        "[package]\nname = \"foo\"\nversion = \"1.0.0\"\nentry = \"src/lib.vis\"\ninclude = [\"src/**\", \"vis.toml\"]\n",
    );
    ghi(&pkg.join("src/lib.vis"), "pub fn so() -> int:\n    42\n");
    let (c, o, e) = vis_home(&pkg, &home, &["pkg", "keygen", "-o", "keys"]);
    assert_eq!(c, 0, "{o}{e}");
    let pub_hex = doc(&pkg.join("keys/ed25519.pub")).trim().to_string();
    let reg = d.join("reg");
    let (c, o, e) = vis_home(
        &pkg,
        &home,
        &[
            "pkg",
            "publish",
            "--registry",
            reg.to_str().unwrap(),
            "--sign-key",
            "keys/ed25519.key",
        ],
    );
    assert_eq!(c, 0, "{o}{e}");
    let app = d.join("app");
    ghi(
        &app.join("vis.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nentry = \"src/main.vis\"\n",
    );
    ghi(
        &app.join("src/main.vis"),
        "use pkg/foo as f\nfn main():\n    print(f.so())\n",
    );
    let (c, o, e) = vis_home(
        &app,
        &home,
        &[
            "add",
            "foo",
            "--registry",
            reg.to_str().unwrap(),
            "--registry-key",
            &pub_hex,
        ],
    );
    assert_eq!(c, 0, "{o}{e}");
    Fixture {
        d,
        home,
        pkg,
        app,
        reg,
    }
}

impl Fixture {
    fn vis(&self, args: &[&str]) -> (i32, String, String) {
        vis_home(&self.app, &self.home, args)
    }
    fn bump_va_publish(&self, ver: &str) -> (i32, String, String) {
        ghi(
            &self.pkg.join("vis.toml"),
            &format!(
                "[package]\nname = \"foo\"\nversion = \"{ver}\"\nentry = \"src/lib.vis\"\ninclude = [\"src/**\", \"vis.toml\"]\n"
            ),
        );
        vis_home(
            &self.pkg,
            &self.home,
            &[
                "pkg",
                "publish",
                "--registry",
                self.reg.to_str().unwrap(),
                "--sign-key",
                "keys/ed25519.key",
            ],
        )
    }
    fn chi_muc(&self) -> PathBuf {
        self.reg.join("index/3/f/foo.json")
    }
    fn don(&self) {
        let _ = std::fs::remove_dir_all(&self.d);
    }
}

fn ghi_cu(p: &Path, bytes: &[u8]) {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).expect("mkdir");
    }
    std::fs::write(p, bytes).expect("ghi");
    let f = std::fs::OpenOptions::new().write(true).open(p).expect("mở");
    let t = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 86400);
    f.set_modified(t).expect("set_modified");
}

/// **ST-1010**: `u32::MAX` không thể là pid thật trên mọi nền (Linux `/proc/<pid>`
/// không tồn tại; macOS/Windows dùng mtime quá hạn trong `ghi_cu`) — bỏ giả định `/proc`.
fn pid_chet() -> u32 {
    u32::MAX
}

#[test]
fn st949_vendor_thanh_cong_khong_sot_tmp_bak() {
    let f = fixture("vok");
    let (c, o, e) = f.vis(&["pkg", "vendor"]);
    assert_eq!(c, 0, "{o}{e}");
    assert!(f.app.join("vendor/foo@1.0.0/vis.toml").is_file());
    // Lần 2 đích đã tồn tại: bak-first thay nguyên tử, không sót tmp/bak.
    let (c, o, e) = f.vis(&["pkg", "vendor"]);
    assert_eq!(c, 0, "{o}{e}");
    let vroot = f.app.join("vendor");
    let sot: Vec<String> = std::fs::read_dir(&vroot)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| n.starts_with(".vendor-tmp-") || n.starts_with(".vendor-bak-"))
                .collect()
        })
        .unwrap_or_default();
    assert!(sot.is_empty(), "không được sót tmp/bak: {sot:?}");
    assert!(f.app.join("vendor/foo@1.0.0/src/lib.vis").is_file());
    f.don();
}

/// **ST-984** — đích vendor là symlink tới thư mục nạn nhân: `pkg vendor` từ chối an toàn
/// (không đi theo link, không sửa nội dung nạn nhân, không sót tmp).
#[cfg(unix)]
#[test]
fn st984_vendor_dich_symlink_bi_tu_choi_an_toan() {
    let f = fixture("vsym");
    let (c, o, e) = f.vis(&["pkg", "vendor"]);
    assert_eq!(c, 0, "{o}{e}");
    let dest = f.app.join("vendor/foo@1.0.0");
    std::fs::remove_dir_all(&dest).unwrap();
    let nan = f.d.join("nan_nhan");
    std::fs::create_dir_all(&nan).unwrap();
    ghi(&nan.join("sentinel.txt"), "NGUYEN");
    std::os::unix::fs::symlink(&nan, &dest).unwrap();
    let (c, o, e) = f.vis(&["pkg", "vendor"]);
    assert_ne!(c, 0, "symlink đích phải bị từ chối: {o}{e}");
    assert_eq!(doc(&nan.join("sentinel.txt")), "NGUYEN");
    assert!(dest.symlink_metadata().unwrap().file_type().is_symlink());
    let sot: Vec<String> = std::fs::read_dir(f.app.join("vendor"))
        .unwrap()
        .flatten()
        .map(|x| x.file_name().to_string_lossy().to_string())
        .filter(|n| n.starts_with(".vendor-bak-") || n.starts_with(".vendor-tmp-"))
        .collect();
    assert!(sot.is_empty(), "không sót bak/tmp: {sot:?}");
    f.don();
}

#[cfg(unix)]
#[test]
fn st949_vendor_loi_giu_ban_cu() {
    use std::os::unix::fs::PermissionsExt;
    let f = fixture("vfail");
    let (c, o, e) = f.vis(&["pkg", "vendor"]);
    assert_eq!(c, 0, "{o}{e}");
    let dest = f.app.join("vendor/foo@1.0.0");
    let truoc = snap_cay(&dest);
    assert!(!truoc.is_empty());
    let vroot = f.app.join("vendor");
    std::fs::set_permissions(&vroot, std::fs::Permissions::from_mode(0o500)).unwrap();
    let (c, o, e) = f.vis(&["pkg", "vendor"]);
    let sau = snap_cay(&dest);
    std::fs::set_permissions(&vroot, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_ne!(c, 0, "vendor phải lỗi khi gốc vendor chỉ-đọc: {o}{e}");
    assert_eq!(sau, truoc, "lỗi giữa chừng phải giữ nguyên bản cũ");
    f.don();
}

#[test]
fn st949_publish_don_tmp_mo_coi() {
    let f = fixture("pubdon");
    let pid = pid_chet();
    let idx = f.chi_muc();
    let t1 = f.reg.join(format!("archives/foo/1.0.0.tar.gz.tmp-{pid}-1"));
    let t2 = idx.parent().unwrap().join(format!("foo.json.tmp-{pid}-1"));
    ghi_cu(&t1, b"rac");
    ghi_cu(&t2, b"rac");
    let (c, o, e) = f.bump_va_publish("1.1.0");
    assert_eq!(c, 0, "{o}{e}");
    assert!(!t1.exists(), "tmp archive mồ côi phải bị dọn");
    assert!(!t2.exists(), "tmp index mồ côi phải bị dọn");
    assert!(f.reg.join("archives/foo/1.1.0.tar.gz").is_file());
    let vt = doc(&idx);
    assert!(vt.contains("\"1.1.0\""), "index thiếu 1.1.0: {vt}");
    f.don();
}

#[test]
fn st949_publish_tmp_song_duoc_giu() {
    // **ST-1011**: trên Linux giữ nhờ `/proc/<pid>` của tiến trình test còn sống;
    // trên non-Linux cơ chế là mtime tươi (< 24h, tệp vừa ghi), không phải pid.
    let f = fixture("pubsong");
    let pid = std::process::id();
    let idx = f.chi_muc();
    let t1 = f.reg.join(format!("archives/foo/1.0.0.tar.gz.tmp-{pid}-1"));
    let t2 = idx.parent().unwrap().join(format!("foo.json.tmp-{pid}-1"));
    ghi(&t1, "song");
    ghi(&t2, "song");
    let (c, o, e) = f.bump_va_publish("1.1.0");
    assert_eq!(c, 0, "{o}{e}");
    assert!(t1.exists(), "tmp của tiến trình sống phải được giữ");
    assert!(t2.exists(), "tmp của tiến trình sống phải được giữ");
    f.don();
}
